# EasyClick IEC Update Service

EasyClick is a server-side solution for updating IEC projects, providing functions such as file upload, version management, and download link generation.

## Project Structure

- `server.js` - Main service logic, handles file upload, version comparison, and download link generation.
- `upload.html` - Simple front-end upload interface.
- `bt_deploy.sh` / `deploy.sh` - Deployment scripts.
- `README_bt.md` - Deployment guide for the BaoTa Panel.

## Features

- Supports uploading `.iec` files via HTTP.
- Automatically generates file MD5 checksums.
- Provides version comparison functionality.
- Supports generating download links by specifying the project name.
- Provides a simple HTML front-end upload page.

## Quick Start

1. Ensure Node.js and npm are installed.
2. Install dependencies:
   ```bash
   npm install
   ```
3. Start the service:
   ```bash
   node server.js
   ```

## Usage Instructions

- Access the `upload.html` page to upload `.iec` files.
- After uploading, the service will generate the corresponding download link.
- Use the `getIecFileDownloadUrl` method to obtain the download URL by project name.
- Use the `compareVersions` method to compare two version numbers.

## Deployment

- For deployment using the BaoTa Panel, please refer to `README_bt.md`.
- Use the `bt_deploy.sh` or `deploy.sh` script for automated deployment.

## License

This project follows the MIT License. For details, please see the `LICENSE` file.

## Contributions

Pull Requests and Issue reports are welcome. Please ensure code style consistency and provide clear commit messages.