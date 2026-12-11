/**
 * EasyClick 项目热更新系统 - 服务器端 [重构优化版]
 *
 * @author 老鬼 <1156346325@qq.com>
 * @version 1.1.0 [重构版]
 * @license MIT
 * @copyright (c) 2025 EasyClick Team
 * @description 一个简单易用的EasyClick项目热更新管理系统的服务器端实现
 * @repository https://gitee.com/Mr_laogui/EasyClickupdateIEC
 *
 * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
 */

const cluster = require('cluster')
const http = require('http')
const url = require('url')
const fs = require('fs')
const path = require('path')
const crypto = require('crypto')
const formidable = require('formidable')
const zlib = require('zlib')
const os = require('os')

// 单例配置加载器
const ConfigLoader = {
    _config: null,
    get: function() {
        if (!this._config) {
            try {
                this._config = require('./config.json');
                
        
                if (!this._config.paths || !this._config.paths.uploadPage || !this._config.paths.projectsDir) {
                    throw new Error('配置文件缺少必需的paths配置');
                }

        
                this._config.server = this._config.server || {
                    uploadTimeoutMs: 30000,
                    port: 3000,
                    maxFileSize: 52428800 // 50MB
                };
                
                this._config.logging = this._config.logging || {
                    maxFiles: 3,
                    maxSize: 1048576 // 1MB
                };

                console.log('[INFO] 配置加载成功:', {
                    paths: this._config.paths,
                    server: this._config.server,
                    logging: this._config.logging
                });
            } catch (error) {
                console.error('[ERROR] 关键配置错误:', error.message);
                process.exit(1);
            }
        }
        return this._config;
    }
};

// 确保初始加载
const config = ConfigLoader.get();

/* ========== 常量定义 ========== */

// 从配置加载
const port = config.server.port
const LOG_FILE = path.join(__dirname, config.paths.logFile)
const MAX_LOG_FILES = config.logging.maxFiles
const MAX_LOG_SIZE = config.logging.maxSize

// 错误消息常量
const ERROR_MESSAGES = {
    FILE_UPLOAD_FAILED: '文件上传失败',
    FILE_DOWNLOAD_FAILED: '文件下载处理失败',
    UPLOAD_PAGE_LOAD_FAILED: '无法加载上传页面',
    RESOURCE_NOT_FOUND: '未找到请求的资源',
    UPLOAD_PAGE_NOT_FOUND: '上传页面不存在',
    PROJECT_FILE_NOT_FOUND: '项目文件不存在',
    INVALID_PROJECT_NAME: '无效的项目名称',
    MISSING_REQUIRED_PARAMS: 'version和project参数必填',
    METHOD_NOT_ALLOWED: '方法不允许',
    CONTENT_TYPE_REQUIRED: 'Content-Type 必须为 multipart/form-data',
    INVALID_FILE_UPLOAD: '无效的文件上传',
    MD5_VALIDATION_FAILED: 'MD5校验失败',
    VERSION_FORMAT_ERROR: '版本号格式错误',
    PROJECT_EXISTS: '项目已存在',
    UPDATE_FILE_NOT_FOUND: '更新文件不存在',
    PROJECT_NAME_EMPTY: '项目名称不能为空',
    PROJECT_NAME_TOO_SHORT: '项目名称太短',
    PROJECT_NAME_INVALID_FORMAT: '项目名称格式无效',
    CONFIG_INVALID_FORMAT: '配置文件格式无效',
    FILE_MD5_VALIDATION_FAILED: '文件MD5校验失败'
};

// 统一工具类
const Utils = {
    /**
     * 生成唯一请求ID
     */
    generateRequestId() {
        return crypto.randomUUID()
    },

    /**
     * 确保目录存在且有权限
     */
    ensureDir(dirPath, description = '目录') {
        try {
            if (!fs.existsSync(dirPath)) {
                fs.mkdirSync(dirPath, { recursive: true })
                Utils.log('INFO', `创建${description}: ${dirPath}`)
            }

            const testFile = path.join(dirPath, `.tmp-${Date.now()}`)
            fs.writeFileSync(testFile, 'test')
            fs.unlinkSync(testFile)
            return true
        } catch (error) {
            Utils.log('ERROR', `${description}权限错误: ${dirPath} - ${error.message}`)
            throw new Error(`${description}操作失败: ${error.message}`)
        }
    },

    /**
     * 基础日志记录器
     */
    log(level, message, context = {}) {
        Utils.rotateLogs()

        const baseEntry = {
            timestamp: new Date().toISOString(),
            level,
            message,
            ...context
        }

        if (context.error instanceof Error) {
            baseEntry.error = context.error.message
            baseEntry.stack = context.error.stack
        }

        const entry = JSON.stringify(baseEntry)
        console.log(`[${baseEntry.timestamp}] [${level}] ${message}`)

        try {

            const logDir = path.dirname(LOG_FILE)
            if (!fs.existsSync(logDir)) {
                fs.mkdirSync(logDir, { recursive: true })
            }

            try {
                fs.accessSync(LOG_FILE, fs.constants.W_OK)
            } catch (e) {

                fs.writeFileSync(LOG_FILE, '')
            }
            
            fs.appendFileSync(LOG_FILE, entry + '\n')
        } catch (err) {
            console.error('日志记录失败:', {
                error: err.message,
                stack: err.stack,
                logFile: LOG_FILE,
                fileExists: fs.existsSync(LOG_FILE),
                fileWritable: (() => {
                    try {
                        fs.accessSync(LOG_FILE, fs.constants.W_OK)
                        return true
                    } catch (e) {
                        return false
                    }
                })()
            })
        }

        try {
            fs.appendFileSync(LOG_FILE, entry + '\n')
        } catch (err) {
            console.error('日志记录失败:', err)
        }
    },

    /**
     * 优化的日志轮转函数
     */
    async rotateLogs() {
        try {
            if (!fs.existsSync(LOG_FILE)) return

            const stats = fs.statSync(LOG_FILE)
            if (stats.size < MAX_LOG_SIZE) return

            const operations = []

            const oldestFile = `${LOG_FILE}.${MAX_LOG_FILES}.gz`
            if (fs.existsSync(oldestFile)) {
                operations.push(fs.promises.unlink(oldestFile))
            }

            for (let i = MAX_LOG_FILES - 1; i > 0; i--) {
                const oldFile = `${LOG_FILE}.${i}.gz`
                const newFile = `${LOG_FILE}.${i + 1}.gz`
                if (fs.existsSync(oldFile)) {
                    operations.push(fs.promises.rename(oldFile, newFile))
                }
            }
            const readStream = fs.createReadStream(LOG_FILE)
            const compress = zlib.createGzip()
            const writeStream = fs.createWriteStream(`${LOG_FILE}.1.gz`)

            await Promise.all([
                ...operations,
                new Promise((resolve, reject) => {
                    pipeline(readStream, compress, writeStream, (err) => {
                        if (err) reject(err)
                        else resolve()
                    })
                }),
                fs.promises.truncate(LOG_FILE, 0)
            ])

            Utils.log('INFO', '日志文件已轮转')
        } catch (error) {
            console.error('日志轮转失败:', error)
        }
    },

    /**
     * 验证项目名称格式
     */
    validateProjectName(projectName) {
        if (!projectName || typeof projectName !== 'string') {
            throw new Error(ERROR_MESSAGES.PROJECT_NAME_EMPTY)
        }

        const trimmed = projectName.trim()
        if (trimmed.length < 2) {
            throw new Error(ERROR_MESSAGES.PROJECT_NAME_TOO_SHORT)
        }

        if (!/^[a-zA-Z0-9][a-zA-Z0-9_-]{1,49}$/.test(trimmed)) {
            throw new Error(ERROR_MESSAGES.PROJECT_NAME_INVALID_FORMAT)
        }

        return true
    },

    /**
     * 解析布尔类型表单字段
     */
    parseBoolField(field) {
        if (field === undefined || field === null) return false
        const val = Array.isArray(field) ? field[0] : field
        return val === 'on' || val === 'true' || val === true
    },

    /**
     * 获取客户端公网IP
     */
    getClientPublicIP(req) {
        let ip = req.headers['x-forwarded-for']

        if (ip) {
            const ips = ip.split(',').map(ip => ip.trim())
            for (const ip of ips) {
                if (!ip.match(/^(10\.|172\.(1[6-9]|2[0-9]|3[0-1])\.|192\.168\.|127\.)/)) {
                    return ip
                }
            }

            if (ips.length > 0) {
                return ips[0];
            }
        }

        ip = req.connection.remoteAddress ||
            req.socket.remoteAddress ||
            (req.connection.socket ? req.connection.socket.remoteAddress : null)

        return ip ? ip.replace(/^::ffff:/, '').split(':')[0] : '127.0.0.1'
    },

    /**
     * 统一响应处理
     */
    createResponse(res, options = {}) {
        const { statusCode = 200, data = null, error = null, contentType = 'application/json', ...details } = options

        res.statusCode = statusCode
        res.setHeader('Content-Type', contentType)
        const response = error ? { error, ...details } : data
        res.end(JSON.stringify(response))
    },

    /**
     * 统一错误响应处理
     */
    sendErrorResponse(res, statusCode, error, details = {}) {
        Utils.createResponse(res, { statusCode, error, ...details })
    },

    /**
     * 统一成功响应处理
     */
    sendSuccessResponse(res, data) {
        Utils.createResponse(res, { data })
    },

    /**
     * 计算文件的MD5哈希值
     */
    calculateMD5(filePath) {
        const fileBuffer = fs.readFileSync(filePath)
        const hashSum = crypto.createHash('md5')
        hashSum.update(fileBuffer)
        return hashSum.digest('hex')
    },

    /**
     * 安全写入文件
     */
    safeWriteFile(filePath, data, description = '文件') {
        try {
            fs.writeFileSync(filePath, data)
            Utils.log('INFO', `${description}保存成功: ${filePath}`)
        } catch (error) {
            Utils.log('ERROR', `${description}保存失败: ${filePath} - ${error.message}`)
            throw error
        }
    }
}





/**
 * 统一版本消息格式化
 * @param {Object} config - 配置对象
 * @param {string} clientVersion - 客户端版本
 * @param {string} serverVersion - 服务器版本
 * @param {boolean} isDowngrade - 是否降级
 * @param {boolean} hasUpdate - 是否有更新
 * @returns {string} 格式化后的消息
 */
function formatVersionMessage(config, clientVersion, serverVersion, isDowngrade, hasUpdate) {
    const getMessageContent = () => {
        if (config.msg && String(config.msg).trim()) {
            return String(config.msg).trim();
        }
        return '优化部分问题';
    };

    if (isDowngrade) {
        return `⚠️ 降级提示（存在兼容性风险）：您当前版本(${clientVersion})高于服务器版本(${serverVersion})。\n\n版本更新内容:\n\n${getMessageContent()}`;
    }
    if (hasUpdate) {
        return `更新提示：新版本可用 (${clientVersion} → ${serverVersion})。\n\n版本更新内容:\n\n${getMessageContent()}`;
    }
    return "当前已是最新版本";
}

/**
 * 统一版本检查处理
 * @param {Object} req - 请求对象
 * @param {Object} res - 响应对象
 * @param {Object} options - 参数对象
 */
function handleVersionCheck(req, res, {projectName, clientVersion, serverVersion, config}) {
    const versionComparison = VersionManager.compare(serverVersion, clientVersion);
    const iecFileInfo = generateDownloadUrl(req, projectName);

    if (iecFileInfo.error) {
        return Utils.sendErrorResponse(res, 404, iecFileInfo.error, {needUpdate: false});
    }

    const clientIP = Utils.getClientPublicIP(req);
    Utils.log('UPDATE', `版本检查 ${projectName} (客户端:${clientVersion} 服务端:${serverVersion}) - IP: ${clientIP}`);

    if (versionComparison === 0) {
        return Utils.sendSuccessResponse(res, {
            version: clientVersion,
            needUpdate: false,
            msg: "当前已是最新版本"
        });
    }

    // 客户端版本高于服务器 => 降级；服务器版本高于客户端 => 升级场景
    const isDowngrade = versionComparison < 0; // 客户端版本更高(若替换将导致降级)
    const hasUpdate = versionComparison > 0; // 服务器版本更高(可升级)

    const response = {
        download_url: iecFileInfo.url,
        version: serverVersion,
        // 降级强制显示；可升级时根据配置决定是否显示
        dialog: isDowngrade || (hasUpdate && config.dialog !== false),
        force:  isDowngrade ? false:config.force||false,
        md5: iecFileInfo.md5,
        download_timeout: config.download_timeout || 300,
        isDowngrade,
        // 仅当服务器版本更高时才需要更新
        needUpdate: hasUpdate,
        msg: formatVersionMessage(config, clientVersion, serverVersion, isDowngrade, hasUpdate)
    };

    if (isDowngrade) {
        Utils.log('WARN', `降级尝试 ${projectName} (${clientVersion} → ${serverVersion}) by ${clientIP}`);
    }

    return Utils.sendSuccessResponse(res, response);
}

/**
 * 生成文件下载URL
 * @param {Object} req - HTTP请求对象
 * @param {string} projectName - 项目名称
 * @returns {Object} 包含url, md5和error的对象
 */
function generateDownloadUrl(req, projectName) {
    const iecFilePath = getProjectFilePath(projectName, 'iec');
    if (!fs.existsSync(iecFilePath)) {
        return {url: "", md5: "", error: ERROR_MESSAGES.UPDATE_FILE_NOT_FOUND};
    }

    return {
        url: `${req.headers['x-forwarded-proto'] || 'http'}://${req.headers.host || ('localhost:' + port)}/download/${projectName}.iec`,
        md5: Utils.calculateMD5(iecFilePath),
        error: null
    };
}


/**
 * 处理文件上传请求
 * @param {Object} req - HTTP请求对象
 * @param {Object} res - HTTP响应对象
 * 功能：
 * 1. 解析multipart/form-data格式的上传请求
 * 2. 验证文件完整性(MD5校验)
 * 3. 处理项目配置信息
 * 4. 执行版本比较和冲突处理
 * 5. 保存文件到projects目录
 * 6. 返回操作结果
 */
async function handleFileUpload(req, res) {
    const ct = String(req.headers['content-type'] || '').toLowerCase();
    if (!ct.startsWith('multipart/form-data')) {
        return Utils.sendErrorResponse(res, 415, ERROR_MESSAGES.CONTENT_TYPE_REQUIRED);
    }

    const config = ConfigLoader.get();
    if (!config.server?.uploadTimeoutMs) {
        return Utils.sendErrorResponse(res, 500, '服务器配置未正确加载');
    }
    const UPLOAD_TIMEOUT_MS = config.server.uploadTimeoutMs;

    const form = new formidable.IncomingForm({
        multiples: false,
        maxFileSize: config.server.maxFileSize,
        allowEmptyFiles: false
    });

    let tmpFilePath = null;
    const parsePromise = new Promise((resolve, reject) => {
        form.parse(req, (err, fields, files) => {
            if (err) return reject(err);
            resolve([fields, files]);
        });
    });

    const timeoutPromise = new Promise((_, reject) => {
        setTimeout(() => reject(new Error('上传超时')), UPLOAD_TIMEOUT_MS);
    });

    try {
        const [fields, files] = await Promise.race([parsePromise, timeoutPromise]);

        const fileArr = files.iecFile;
        const iecFile = Array.isArray(fileArr) ? fileArr[0] : fileArr;
        if (!iecFile?.filepath || iecFile.size === 0) {
            throw new Error(ERROR_MESSAGES.INVALID_FILE_UPLOAD);
        }
        tmpFilePath = iecFile.filepath;

        const fileData = fs.readFileSync(iecFile.filepath);

        const fileBuffer = fs.readFileSync(iecFile.filepath);
        const calculatedMd5 = crypto.createHash('md5').update(fileBuffer).digest('hex');
        const providedMd5 = Array.isArray(fields.md5) ? fields.md5[0] : fields.md5;

        if (providedMd5 && providedMd5 !== calculatedMd5) {
            throw new Error(`${ERROR_MESSAGES.MD5_VALIDATION_FAILED}: 接收 ${calculatedMd5}, 预期 ${providedMd5}`);
        }

        const uploadConfig = { ...getUpdateConfigFromFields(fields), md5: calculatedMd5 };
        const iecFilePath = getProjectFilePath(uploadConfig.projectName, 'iec');
        const configFilePath = getProjectFilePath(uploadConfig.projectName, 'config');
        const isReplacing = fs.existsSync(iecFilePath);

        const existingConfig = readProjectConfig(uploadConfig.projectName);
        let versionComparisonResult = 0;
        let existingVersion = "0.0.0";

        uploadConfig.dialog = true;

        if (isReplacing) {
            existingVersion = existingConfig?.version || "0.0.0";
            versionComparisonResult = VersionManager.compare(existingVersion, uploadConfig.version);

            if (!Utils.parseBoolField(fields.confirmReplace)) {
                return handleProjectConflict(res, {
                    projectName: uploadConfig.projectName,
                    existingVersion,
                    newVersion: uploadConfig.version,
                    versionComparison: versionComparisonResult
                });
            }
        }

        Utils.ensureDir(path.join(__dirname, 'projects'), '项目目录');

        if (!uploadConfig.md5) {
            throw new Error('MD5值未正确计算');
        }

        saveProjectFiles(iecFilePath, configFilePath, fileData, uploadConfig);

        const clientIP = Utils.getClientPublicIP(req);


        Utils.log('INFO', '文件保存成功', {
            project: config.projectName,
            version: config.version,
            clientIP,
            filePath: iecFilePath,
            configPath: configFilePath
        });

        let message = isReplacing ? '文件更新成功' : '文件上传成功';
        if (isReplacing) {
            if (versionComparisonResult > 0) {
                message += ` (版本降级: ${existingConfig.version} → ${config.version})`;
                config.dialog = true;
                config.msg = `⚠️ 降级提示：您当前版本(${existingConfig.version})高于提交版本(${config.version})`;


                Utils.log('UPDATE', `版本降级完成: ${config.projectName} (${existingConfig.version} → ${config.version})`, {
                    project: config.projectName,
                    clientIP: clientIP,
                    oldVersion: existingConfig.version,
                    newVersion: config.version,
                    operation: 'downgrade'
                });
            } else if (versionComparisonResult < 0) {
                message += ` (版本升级: ${existingConfig.version} → ${config.version})`;

                Utils.log('UPDATE', `版本升级完成: ${config.projectName} (${existingConfig.version} → ${config.version})`, {
                    project: config.projectName,
                    clientIP: clientIP,
                    oldVersion: existingConfig.version,
                    newVersion: config.version,
                    operation: 'upgrade'
                });
            } else {
                message += ` (版本相同: ${existingConfig.version})`;

                Utils.log('UPDATE', `文件更新成功 (版本相同: ${existingConfig.version})`, {
                    project: config.projectName,
                    clientIP: clientIP,
                    version: config.version,
                    operation: 'same_version_update'
                });
            }
        } else {

            Utils.log('UPDATE', `新项目上传成功: ${config.projectName} (版本: ${config.version})`, {
                project: config.projectName,
                clientIP: clientIP,
                version: config.version,
                operation: 'new_upload'
            });
        }

        return Utils.sendSuccessResponse(res, {
            message,
            md5: calculatedMd5,
            size: fileData.length,
            projectName: config.projectName,
            version: config.version
        });
    } catch (error) {
        const fullError = {
            message: error.message,
            stack: error.stack,
            config: config ? {
                projectName: config.projectName,
                version: config.version
            } : null,
            request: {
                method: req.method,
                url: req.url,
                headers: {
                    'content-type': req.headers['content-type'],
                    'content-length': req.headers['content-length']
                }
            }
        };
        Utils.log('ERROR', ERROR_MESSAGES.FILE_UPLOAD_FAILED, fullError);
        return Utils.sendErrorResponse(res, 400, error.message, {
            debugId: req.requestId
        });
    } finally {
        if (tmpFilePath && fs.existsSync(tmpFilePath)) {
            try { fs.unlinkSync(tmpFilePath); } catch (_) {}
        }
    }
}

/**
 * 标准化项目配置
 * @param {Object} fields - 原始表单字段
 * @returns {{
 *   projectName: string,
 *   version: string,
 *   dialog: boolean,
 *   msg: string,
 *   force: boolean,
 *   download_timeout: number
 * }}
 */
function getUpdateConfigFromFields(fields) {
    const getVal = (field, def) =>
        field ? (Array.isArray(field) ? field[0] : field) : def;

    const projectName = getVal(fields.projectName, 'default');
    Utils.validateProjectName(projectName);

    const version = getVal(fields.version, '1.0.0');
    if (!VersionManager.isValid(version)) {
        throw new Error(ERROR_MESSAGES.VERSION_FORMAT_ERROR);
    }


    const msg = getVal(fields.msg, '优化部分问题');

    return {
        projectName,
        version,
        dialog: Utils.parseBoolField(getVal(fields.dialog, 'on')),
        msg: msg || '优化部分问题',  // 明确设置默认值
        force: Utils.parseBoolField(getVal(fields.force, 'off')),
        download_timeout: parseInt(getVal(fields.timeout, '60'))
    };
}

/* ========== 版本管理 ========== */

/**
 * 版本管理工具类
 */
const VersionManager = {
    /**
     * 比较两个版本号
     * @param {string} serverVersion - 服务器版本
     * @param {string} clientVersion - 客户端版本
     * @returns {number}
     *   1: 服务器版本更高(应降级)
     *   -1: 客户端版本更高(应升级)
     *   0: 版本相同
     */
    compare(serverVersion, clientVersion) {
        const normalize = (version) => {
            version = String(version || '0.0.0').trim();
            const parts = version.replace(/[^\d.]/g, '')
                .split('.')
                .map(part => Math.max(0, parseInt(part) || 0));
            while (parts.length < 3) parts.push(0);
            return parts.slice(0, 3);
        };

        const v1 = normalize(serverVersion);
        const v2 = normalize(clientVersion);

        for (let i = 0; i < 3; i++) {
            if (v1[i] > v2[i]) {
                // 调试日志已移除
                return 1; // 服务器版本更高
            }
            if (v1[i] < v2[i]) {
                // 调试日志已移除
                return -1; // 客户端版本更高
            }
        }
        // 调试日志已移除
        return 0;
    },

    /**
     * 标准化版本号
     * @param {string} version - 版本号
     * @returns {string} 标准化后的版本号
     */
    normalize(version) {
        return String(version || '0.0.0').trim();
    },

    /**
     * 验证版本号格式
     * @param {string} version - 版本号
     * @returns {boolean} 是否有效
     */
    isValid(version) {
        const normalized = VersionManager.normalize(version);
        return /^\d+(\.\d+)*$/.test(normalized) && !/^\.|\.$|\.\./.test(normalized);
    },

    /**
     * 生成版本更新消息（简化版）
     * @param {string} oldVersion - 旧版本
     * @param {string} newVersion - 新版本
     * @param {number} comparison - 比较结果
     * @returns {string} 版本更新消息
     */
    getUpdateMessage(oldVersion, newVersion, comparison) {
        if (comparison > 0) {
            return `降级: ${oldVersion} → ${newVersion}`;
        } else if (comparison < 0) {
            return `升级: ${oldVersion} → ${newVersion}`;
        } else {
            return '版本相同';
        }
    }
};

/* ========== 文件操作 ========== */

/**
 * 获取项目文件存储路径
 * @param {string} projectName - 项目名称
 * @param {string} [fileType='iec'] - 文件类型 (iec, config, temp)
 * @returns {string} 完整文件路径
 */
function getProjectFilePath(projectName, fileType = 'iec') {
    const extensions = {
        iec: '.iec',
        config: '.json',
        temp: '.tmp'
    };

    const ext = extensions[fileType] || fileType;
    return path.join(__dirname, 'projects', `${projectName}${ext}`);
}


/**
 * 读取项目配置文件
 * @param {string} configPath - 配置文件路径
 * @returns {Object} 配置对象
 */
function readProjectConfig(projectName) {
    try {

        const configPath = path.join(__dirname, 'projects', `${projectName}.json`);

        if (!fs.existsSync(configPath)) {
            return { version: '0.0.0', projectName };
        }

        try {
            const configContent = fs.readFileSync(configPath, 'utf8');
            const config = JSON.parse(configContent);

            if (typeof config !== 'object' || config === null) {
                throw new Error(ERROR_MESSAGES.CONFIG_INVALID_FORMAT);
            }

            if (!config.version || typeof config.version !== 'string') {
                config.version = '0.0.0';
            } else if (!VersionManager.isValid(config.version)) {
                config.version = '0.0.0';
            }

            return config;
        } catch (error) {
            Utils.log('ERROR', `读取配置文件失败: ${configPath} - ${error.message}`);
            return { version: '0.0.0', projectName };
        }

    } catch (error) {
        Utils.log('ERROR', `读取项目配置失败: ${projectName} - ${error.message}`);
        throw new Error(`项目配置读取失败: ${error.message}`);
    }
}


/**
 * 处理项目冲突响应
 * @param {Object} res - HTTP响应对象
 * @param {Object} params - 参数对象
 */
function handleProjectConflict(res, {projectName, existingVersion, newVersion, versionComparison}) {
    const isDowngrade = versionComparison > 0;
    const isUpgrade = versionComparison < 0;

    const versionWarning = isDowngrade
        ? `⚠️ 降级警告：服务器版本(${existingVersion}) > 提交版本(${newVersion})`
        : isUpgrade
            ? `🟢 升级提示：服务器版本(${existingVersion}) < 提交版本(${newVersion})`
            : `🔄 版本确认：服务器版本(${existingVersion}) = 提交版本(${newVersion})`;

    Utils.sendErrorResponse(res, 409, ERROR_MESSAGES.PROJECT_EXISTS, {
        projectExists: true,
        projectName,
        existingVersion,
        newVersion,
        versionComparison,
        versionWarning,
        versionConflict: versionComparison <= 0,
        canAutoReplace: false
    });
}

// 统一的目录管理器
const requiredDirs = ['logs', 'projects'];

function initRequiredDirs() {
    if (global.__directoriesInitialized) return;
    
    try {

        if (!fs.existsSync('api/logs')) {
            fs.mkdirSync('api/logs', { recursive: true });
        }
        if (!fs.existsSync(LOG_FILE)) {
            fs.writeFileSync(LOG_FILE, '');
        }
        global.__directoriesInitialized = true;
    } catch (error) {
        console.error('目录初始化失败:', error.message);
    }
}

// 初始化所有必要目录
initRequiredDirs();

/**
 * 保存项目文件
 * @param {string} iecFilePath - 项目文件路径
 * @param {string} configFilePath - 配置文件路径
 * @param {Buffer} fileData - 文件数据
 * @param {Object} config - 配置对象
 */
function saveProjectFiles(iecFilePath, configFilePath, fileData, config) {
    const tmpIec = `${iecFilePath}.tmp`;
    const tmpCfg = `${configFilePath}.tmp`;

    try {
        Utils.safeWriteFile(tmpIec, fileData, '项目临时文件');
        Utils.safeWriteFile(tmpCfg, JSON.stringify(config, null, 2), '配置临时文件');

        const actualMD5 = Utils.calculateMD5(tmpIec);
        if (actualMD5 !== config.md5) {
            Utils.log('ERROR', 'MD5校验失败', {
                expectedMD5: config.md5,
                actualMD5,
                fileSize: fs.statSync(tmpIec).size,
                first100Bytes: fs.readFileSync(tmpIec).slice(0, 100).toString('hex'),
                config: JSON.stringify(config, null, 2)
            });
            throw new Error(`${ERROR_MESSAGES.FILE_MD5_VALIDATION_FAILED}: 预期 ${config.md5}, 实际 ${actualMD5}`);
        }

        try {

            if (!fs.existsSync(tmpIec)) {
                throw new Error(`临时IEC文件不存在: ${tmpIec}`);
            }
            if (!fs.existsSync(tmpCfg)) {
                throw new Error(`临时配置文件不存在: ${tmpCfg}`);
            }
            try {
                const testFile = path.join(path.dirname(iecFilePath), `.perm-test-${Date.now()}`);
                fs.writeFileSync(testFile, 'test');
                fs.unlinkSync(testFile);
            } catch (permError) {
                throw new Error(`目标目录不可写: ${permError.message}`);
            }

            fs.renameSync(tmpIec, iecFilePath);

            fs.renameSync(tmpCfg, configFilePath);
            
            Utils.log('INFO', '文件重命名成功', {
                iecFileSize: fs.statSync(iecFilePath).size,
                configFileSize: fs.statSync(configFilePath).size,
                iecFileMD5: Utils.calculateMD5(iecFilePath),
                configFileMD5: Utils.calculateMD5(configFilePath)
            });
        } catch (renameError) {
            Utils.log('ERROR', '文件重命名失败', {
                error: renameError.message,
                stack: renameError.stack,
                tmpIecExists: fs.existsSync(tmpIec),
                iecPathExists: fs.existsSync(iecFilePath),
                tmpCfgExists: fs.existsSync(tmpCfg),
                cfgPathExists: fs.existsSync(configFilePath)
            });
            throw renameError;
        }
    } catch (err) {
        try { if (fs.existsSync(tmpIec)) fs.unlinkSync(tmpIec); } catch (_) {}
        try { if (fs.existsSync(tmpCfg)) fs.unlinkSync(tmpCfg); } catch (_) {}
        throw err;
    }
}

/* ========== 服务器核心 ========== */

/**
 * 路由配置
 * @type {Object.<string, function>}
 */
// 获取系统状态信息
function getSystemStats() {
    const stats = {
        cpu: {
            usage: 0,
            cores: os.cpus().length
        },
        memory: {
            total: 0,
            used: 0,
            free: 0,
            usage: 0
        },
        disk: {
            total: 0,
            free: 0,
            usage: 0
        },
        appMemory: process.memoryUsage().rss
    };

    try {

        if (process.platform === 'win32') {

            stats.cpu.usage = 0.3; // 需要实际实现
        } else {

            const loadavg = os.loadavg();
            stats.cpu.usage = loadavg[0] / stats.cpu.cores;
        }

        stats.memory.total = os.totalmem();
        stats.memory.free = os.freemem();
        stats.memory.used = stats.memory.total - stats.memory.free;
        stats.memory.usage = stats.memory.used / stats.memory.total;

        try {

            if (process.platform === 'win32') {
                stats.disk.total = 0;
                stats.disk.free = 0;
                stats.disk.usage = 0;
                stats.disk.freeGB = '暂无数据';
                stats.disk.totalGB = '暂无数据';
                stats.disk.usedGB = '暂无数据';
            } else {
                const disk = require('diskusage');
                const diskInfo = disk.checkSync(process.cwd());
                stats.disk.total = Math.max(0, diskInfo.total || 0);
                stats.disk.free = Math.max(0, diskInfo.free || 0);
                stats.disk.usage = diskInfo.total > 0 ?
                    Math.min(1, Math.max(0, (diskInfo.total - diskInfo.free) / diskInfo.total)) : 0;
            }
        } catch (error) {

            try {
                if (process.platform !== 'win32') {
                    const fs = require('fs');
                    const statsFs = fs.statfsSync(process.cwd());
                    const blockSize = statsFs.frsize || statsFs.bsize;
                    stats.disk.total = Math.max(0, blockSize * statsFs.blocks);
                    stats.disk.free = Math.max(0, blockSize * statsFs.bfree);
                    stats.disk.usage = stats.disk.total > 0 ?
                        Math.min(1, Math.max(0, (stats.disk.total - stats.disk.free) / stats.disk.total)) : 0;
                }
            } catch (fallbackError) {
                Utils.log('ERROR', '磁盘空间检测失败', {
                    primaryError: error.message,
                    fallbackError: fallbackError.message
                });
            }
        }

        const GB = 1024 * 1024 * 1024;
        try {
            stats.disk.total = stats.disk.total || 0;
            stats.disk.free = stats.disk.free || 0;
            stats.disk.usage = stats.disk.usage || 0;
            const freeGB = (stats.disk.free / GB).toFixed(2);
            const totalGB = (stats.disk.total / GB).toFixed(2);
            const usedGB = ((stats.disk.total - stats.disk.free) / GB).toFixed(2);

            stats.disk.freeGB = `${freeGB}GB`;
            stats.disk.totalGB = `${totalGB}GB`;
            stats.disk.usedGB = `${usedGB}GB`;
            stats.disk.usageDisplay = `${Math.round(stats.disk.usage * 100)}% (${freeGB}GB可用)`;

        } catch (error) {
            Utils.log('ERROR', '磁盘空间显示格式化失败', { error: error.message });
            stats.disk.usageDisplay = 'N/A';
        }

    } catch (error) {
        Utils.log('ERROR', '获取系统状态失败', { error: error.message });
    }

    return stats;
}

// 处理系统状态请求
function handleSystemStats(req, res) {
    try {
        const stats = getSystemStats();
        Utils.sendSuccessResponse(res, stats);
    } catch (error) {
        Utils.log('ERROR', '系统状态API错误', { error: error.message });
        Utils.sendErrorResponse(res, 500, '获取系统状态失败');
    }
}

const routes = {
    'GET /api/system-stats': {
        exact: true,
        handler: handleSystemStats
    },
    'GET /download/:project': {
        exact: true,
        handler: handleDownload
    },
    'GET /update': {
        exact: true,
        handler: handleUpdateCheck
    },
    'GET /server.log': {
        exact: true,
        handler: handleServerLog
    },
    'DELETE /server.log': {
        exact: true,
        handler: handleServerLog
    },
    'GET /bg.png': {
        exact: true,
        handler: handleStaticFile
    },
    'GET /image/bg.png': {
        exact: true,
        handler: handleStaticFile
    },
    'GET /': handleUploadRoute,
    'GET /upload': handleUploadRoute,
    'GET /logs.html': handleFormattedLogPage,
    'POST /upload': {
        exact: true,
        handler: (req, res) => {
  
            try {

                const uploadDir = path.join(__dirname, 'projects');
                if (!fs.existsSync(uploadDir)) {
                    fs.mkdirSync(uploadDir, { recursive: true });
                }


                const testFile = path.join(uploadDir, `.perm-test-${Date.now()}`);
                fs.writeFileSync(testFile, 'test');
                fs.unlinkSync(testFile);

                return handleFileUpload(req, res);
            } catch (err) {
                console.error('[ERROR] Upload setup failed:', err);
                return Utils.sendErrorResponse(res, 500, '上传初始化失败', {
                    error: err.message
                });
            }
        }
    }
};


/**
 * 主请求处理器
 */
/**
 * 识别无需记录日志的噪声请求
 * @param {string} pathname
 * @param {string} userAgent
 * @returns {boolean}
 */
function isNoiseRequest(pathname, userAgent = '') {

    const noisePrefixes = [
        '/favicon.ico',
        '/robots.txt',
        '/.well-known',
        '/.well-known/appspecific/com.chrome.devtools.json',
        '/server.log',
        '/image/',
        '/bg.png',
        '/api/bg.png',
        '/upload.html',
        '/logs.html',
        '/upload',  // 添加upload路径过滤
        '/download' // 添加download路径过滤
    ];

    if (noisePrefixes.some(p => pathname === p || pathname.startsWith(p))) return true;


    const staticExtensions = ['.png', '.jpg', '.jpeg', '.gif', '.css', '.js', '.ico', '.svg', '.woff', '.woff2', '.ttf', '.html'];
    if (staticExtensions.some(ext => pathname.toLowerCase().endsWith(ext))) return true;


    const ua = String(userAgent || '').toLowerCase();
    if (ua.includes('inspector') || ua.includes('crawler') || ua.includes('spider') ||
        ua.includes('bot') || ua.includes('debug') || ua.includes('devtools')) return true;

    if (pathname === '/' || pathname === '/health' || pathname === '/status') return true;

    return false;
}

const requestHandler = (req, res) => {

    req.requestId = Utils.generateRequestId()
    req.startTime = Date.now()
    const { pathname, query } = url.parse(req.url, true);

    const routeKey = `${req.method} ${pathname.split('/')[1] ? `/${pathname.split('/')[1]}` : '/'}`;

    try {

        if (!isNoiseRequest(pathname, req.headers['user-agent'])) {

            const importantPaths = ['/update', '/download/', '/upload'];
            const isImportantRequest = importantPaths.some(p => pathname.startsWith(p));

            if (isImportantRequest || req.method === 'POST') {
                Utils.log('REQUEST', `${req.method} ${pathname} - IP: ${Utils.getClientPublicIP(req)}`, {
                    requestId: req.requestId
                });
            }
        }


        let handler = null;
        const [method, path] = routeKey.split(' ');


        // 调试日志已移除


        for (const [route, config] of Object.entries(routes)) {
            const [routeMethod, routePath] = route.split(' ');

            if (method !== routeMethod) continue;

            if (routePath.includes(':')) {
                const routeParts = routePath.split('/');
                const pathParts = pathname.split('/');

                if (routeParts.length !== pathParts.length) continue;

                let isMatch = true;
                for (let i = 0; i < routeParts.length; i++) {
                    if (routeParts[i].startsWith(':')) continue;
                    if (routeParts[i] !== pathParts[i]) {
                        isMatch = false;
                        break;
                    }
                }

                if (isMatch) {
                    handler = typeof config === 'object' ? config.handler : config;
                    break;
                }
            }

            else if (pathname === routePath) {
                handler = typeof config === 'object' ? config.handler : config;
                break;
            }
        }

        if (handler) {
            return handler(req, res, { pathname, query });
        }

        Utils.sendErrorResponse(res, 404, ERROR_MESSAGES.RESOURCE_NOT_FOUND, {
            availableEndpoints: Object.keys(routes)
        });
    } catch (error) {
        Utils.log('ERROR', `请求处理失败: ${error.message}`);
        Utils.sendErrorResponse(res, error.statusCode || 500, error.message);
    }
};

// 创建 HTTP 服务器
const server = http.createServer(requestHandler);

// 移除基准测试路由

/**
 * 处理上传页面请求
 * @param {Object} req - HTTP请求对象
 * @param {Object} res - HTTP响应对象
 */
function handleUploadRoute(req, res) {
    const htmlPath = path.join(__dirname, config.paths.uploadPage);

    if (!fs.existsSync(htmlPath)) {
        return Utils.sendErrorResponse(res, 404, ERROR_MESSAGES.UPLOAD_PAGE_NOT_FOUND);
    }

    try {
        const content = fs.readFileSync(htmlPath, 'utf8');
        res.statusCode = 200;
        res.setHeader('Content-Type', 'text/html; charset=utf-8');
        res.end(content);
    } catch (error) {
        Utils.log('ERROR', `上传页面加载失败: ${error.message}`);
        Utils.sendErrorResponse(res, 500, ERROR_MESSAGES.UPLOAD_PAGE_LOAD_FAILED);
    }
}

/**
 * 处理静态文件请求
 */
function handleStaticFile(req, res, { pathname }) {
    if (req.method !== 'GET') {
        return Utils.sendErrorResponse(res, 405, ERROR_MESSAGES.METHOD_NOT_ALLOWED);
    }

    const allowedFiles = ['bg.png', 'image/bg.png'];

    const filePath = pathname.startsWith('/') ? pathname.substring(1) : pathname;

    if (!allowedFiles.includes(filePath)) {
        return Utils.sendErrorResponse(res, 404, ERROR_MESSAGES.RESOURCE_NOT_FOUND);
    }

    const fullPath = path.join(__dirname, filePath);

    if (!fs.existsSync(fullPath)) {
        return Utils.sendErrorResponse(res, 404, `文件 ${filePath} ${ERROR_MESSAGES.RESOURCE_NOT_FOUND}`);
    }

    try {
        const stat = fs.statSync(fullPath);
        const fileData = fs.readFileSync(fullPath);
        const mimeType = getMimeType(filePath);

        res.statusCode = 200;
        res.setHeader('Content-Type', mimeType);
        res.setHeader('Content-Length', fileData.length);
        res.setHeader('Cache-Control', 'public, max-age=3600'); // 缓存1小时
        res.end(fileData);
    } catch (error) {
        Utils.log('ERROR', `静态文件处理失败: ${error.message}`, {
            file: filePath,
            error: error.message
        });
        Utils.sendErrorResponse(res, 500, '文件读取失败');
    }
}

/**
 * 获取文件MIME类型
 */
function getMimeType(fileName) {
    const ext = path.extname(fileName).toLowerCase();
    const mimeTypes = {
        '.png': 'image/png',
        '.jpg': 'image/jpeg',
        '.jpeg': 'image/jpeg',
        '.gif': 'image/gif',
        '.ico': 'image/x-icon',
        '.css': 'text/css',
        '.js': 'application/javascript',
        '.html': 'text/html'
    };
    return mimeTypes[ext] || 'application/octet-stream';
}

/**
 * 优化的流式文件下载处理
 */
function handleDownload(req, res, { pathname }) {
    if (req.method !== 'GET') {
        return Utils.sendErrorResponse(res, 405, ERROR_MESSAGES.METHOD_NOT_ALLOWED);
    }

    const pathParts = pathname.split('/');
    const projectName = pathParts[2]?.replace(/\.iec$/, '');

    if (!projectName) {
        return Utils.sendErrorResponse(res, 400, ERROR_MESSAGES.INVALID_PROJECT_NAME);
    }

    try {
        Utils.validateProjectName(projectName);
        const iecFilePath = getProjectFilePath(projectName, 'iec');

        if (!fs.existsSync(iecFilePath)) {
            return Utils.sendErrorResponse(res, 404, `项目文件 ${projectName}.iec ${ERROR_MESSAGES.PROJECT_FILE_NOT_FOUND}`);
        }

        const stat = fs.statSync(iecFilePath);
        const lastModified = stat.mtime.toUTCString();
        const etag = `"${Utils.calculateMD5(iecFilePath)}"`;


        const ifNoneMatch = req.headers['if-none-match'];
        const ifModifiedSince = req.headers['if-modified-since'];
        if ((ifNoneMatch && ifNoneMatch === etag) ||
            (ifModifiedSince && new Date(ifModifiedSince).getTime() >= stat.mtime.getTime())) {
            res.statusCode = 304;
            res.setHeader('ETag', etag);
            res.setHeader('Last-Modified', lastModified);
            res.setHeader('Cache-Control', 'public, max-age=300, must-revalidate');
            Utils.log('DOWNLOAD', `文件缓存命中: ${projectName}.iec - IP: ${Utils.getClientPublicIP(req)}`);
            return res.end();
        }


        res.statusCode = 200;
        res.setHeader('Content-Type', 'application/octet-stream');
        res.setHeader('Content-Disposition', `attachment; filename="${projectName}.iec"`);
        res.setHeader('Content-Length', stat.size);
        res.setHeader('ETag', etag);
        res.setHeader('Last-Modified', lastModified);
        res.setHeader('Cache-Control', 'public, max-age=300, must-revalidate');

        const readStream = fs.createReadStream(iecFilePath);
        readStream.on('error', (err) => {
            Utils.log('ERROR', '文件流传输错误', {
                project: projectName,
                error: err.message
            });
            if (!res.headersSent) {
                Utils.sendErrorResponse(res, 500, ERROR_MESSAGES.FILE_DOWNLOAD_FAILED);
            }
        });

        readStream.pipe(res);

        Utils.log('DOWNLOAD', `文件下载开始: ${projectName}.iec (${stat.size} bytes) - IP: ${Utils.getClientPublicIP(req)}`);
    } catch (error) {
        Utils.log('ERROR', ERROR_MESSAGES.FILE_DOWNLOAD_FAILED, {
            project: projectName,
            error: error.message
        });
        Utils.sendErrorResponse(res, 500, ERROR_MESSAGES.FILE_DOWNLOAD_FAILED);
    }
}

/**
 * 处理服务器日志查看请求
 */
function handleServerLog(req, res, { query }) {

    if (req.method === 'DELETE' && query.action === 'clear') {
        return handleClearLogs(req, res);
    }

    if (req.method !== 'GET') {
        return Utils.sendErrorResponse(res, 405, '方法不允许');
    }

    try {

        if (query.raw === 'true') {
            return handleRawLog(req, res);
        }

        return handleFormattedLogPage(req, res);
    } catch (error) {
        Utils.log('ERROR', '日志处理失败', {
            error: error.message
        });
        Utils.sendErrorResponse(res, 500, '日志处理失败');
    }
}

/**
 * 处理原始日志文件请求
 */
function handleRawLog(req, res) {
    if (!fs.existsSync(LOG_FILE)) {
        return Utils.sendErrorResponse(res, 404, '日志文件不存在');
    }
    const logContent = fs.readFileSync(LOG_FILE, 'utf8');
    res.statusCode = 200;
    res.setHeader('Content-Type', 'text/plain; charset=utf-8');
    res.setHeader('Content-Disposition', 'inline');
    res.end(logContent);
}

/**
 * 处理清空日志请求
 */
function handleClearLogs(req, res) {
    if (req.method !== 'DELETE') {
        return Utils.sendErrorResponse(res, 405, '方法不允许');
    }

    try {
        if (fs.existsSync(LOG_FILE)) {
            fs.writeFileSync(LOG_FILE, '');
        
            console.log('INFO: 日志文件已清空');
        }

        Utils.sendSuccessResponse(res, { message: '日志已清空' });
    } catch (error) {
        console.error('ERROR: 清空日志失败 -', error.message);
        Utils.sendErrorResponse(res, 500, '清空日志失败');
    }
}

/**
 * 处理格式化日志页面请求
 */
function handleFormattedLogPage(req, res) {
    const logsHtmlPath = path.join(__dirname, config.paths.logPage);

    if (!fs.existsSync(logsHtmlPath)) {
        return Utils.sendErrorResponse(res, 404, '日志页面不存在');
    }

    try {
        const content = fs.readFileSync(logsHtmlPath, 'utf8');
        res.statusCode = 200;
        res.setHeader('Content-Type', 'text/html; charset=utf-8');
        res.end(content);

    } catch (error) {
        Utils.log('ERROR', '日志页面加载失败', {
            error: error.message
        });
        Utils.sendErrorResponse(res, 500, '日志页面加载失败');
    }
}

/**
 * 处理更新检查请求
 */
function handleUpdateCheck(req, res, { query }) {
    if (req.method !== 'GET') {
        return Utils.sendErrorResponse(res, 405, '方法不允许');
    }

    const version = query.version?.toString()?.trim() || '';
    const project = query.project?.toString()?.trim() || '';

    if (!version || !project) {
        return Utils.sendErrorResponse(res, 400, ERROR_MESSAGES.MISSING_REQUIRED_PARAMS);
    }

    const cleanProject = project.trim();

    try {
        Utils.validateProjectName(cleanProject);
        const config = readProjectConfig(cleanProject);

        return handleVersionCheck(req, res, {
            projectName: cleanProject,
            clientVersion: version,
            serverVersion: config.version || "0.0.0",
            config
        });

    } catch (error) {
        Utils.log('ERROR', '版本检查失败', {
            project: cleanProject,
            version: version,
            error: error.message
        });
        return Utils.sendErrorResponse(res, 400, error.message);
    }
}


// Cluster模式主进程逻辑
function runMaster() {
    const cpuCount = os.cpus().length
    console.log(`主进程 ${process.pid} 启动，创建 ${cpuCount} 个工作进程`)

    for (let i = 0; i < cpuCount; i++) {
        cluster.fork()
    }

    cluster.on('exit', (worker) => {
        console.log(`工作进程 ${worker.process.pid} 退出，重新启动...`)
        cluster.fork()
    })
}

// 工作进程逻辑
function runWorker() {

    function getServerIPs() {
        const os = require('os')
        const interfaces = os.networkInterfaces()
        const addresses = []

        for (const name of Object.keys(interfaces)) {
            for (const iface of interfaces[name]) {

                if (iface.internal || iface.family !== 'IPv4') continue
                addresses.push(iface.address)
            }
        }

        return addresses.length > 0 ? addresses : ['localhost']
    }

    server.listen(port, () => {
        const ips = getServerIPs()
        ips.forEach(ip => {
            Utils.log('INFO', `工作进程 ${process.pid} 启动，运行在 http://${ip}:${port}`)
        })
    })
}

// 根据是否主进程选择运行模式
if (cluster.isMaster) {
    runMaster()
} else {
    runWorker()
}