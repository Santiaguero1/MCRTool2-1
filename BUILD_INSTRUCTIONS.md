# MCR Compare Tool - Desktop Build Instructions

## Overview
The MCR Compare Tool is built as a standalone desktop application using Tauri. This creates native executables for Windows (.msi), macOS (.dmg), and Linux (.deb, .rpm, .appimage) that work completely offline with SQLite database storage and Rust-powered backend processing.

## Prerequisites

### System Requirements
- **Node.js** (version 18 or higher)
- **Rust** (latest stable version)
- **System dependencies** (varies by target platform)

### Platform-Specific Requirements

#### Windows
- Microsoft Visual Studio Build Tools or Visual Studio with C++ workload
- Windows SDK

#### macOS
- Xcode Command Line Tools
- For universal binaries: both `aarch64-apple-darwin` and `x86_64-apple-darwin` targets

#### Linux
- Build essentials (gcc, make, etc.)
- Additional packages for specific bundle formats:
  - For .deb: `dpkg-dev`
  - For .rpm: `rpm-build`
  - For .appimage: `AppImageTool`

## Build Process

### 1. Install Dependencies
```bash
# Install Node.js dependencies
npm install

# Install Rust if not already installed
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add additional Rust targets for cross-compilation (optional)
rustup target add aarch64-apple-darwin    # For macOS ARM64
rustup target add x86_64-apple-darwin     # For macOS Intel
rustup target add x86_64-pc-windows-msvc  # For Windows x64
```

### 2. Development Mode
```bash
# Run in development mode with hot-reloading
npm run tauri dev

# This will:
# - Start the frontend development server (Vite)
# - Compile and run the Rust Tauri backend with SQLite
# - Open the desktop application window
# - Enable hot-reloading for both frontend and backend changes
# - Use Tauri commands instead of HTTP API calls for offline functionality
```

### 3. Production Build
```bash
# Build the frontend for production
npm run build

# Build the complete desktop application with all installer types
npm run tauri build

# For specific platforms/targets
npx tauri build --target x86_64-pc-windows-msvc  # Windows 64-bit
npx tauri build --target aarch64-apple-darwin    # macOS ARM64 (Apple Silicon)
npx tauri build --target x86_64-apple-darwin     # macOS Intel
npx tauri build --target x86_64-unknown-linux-gnu # Linux 64-bit
```

### 4. Bundle-Specific Builds (Linux)
```bash
# Create .deb package only
npx tauri build --bundles deb

# Create .rpm package only
npx tauri build --bundles rpm

# Create AppImage only
npx tauri build --bundles appimage

# Create multiple bundle types
npx tauri build --bundles deb,rpm,appimage
```

## Configuration Options

### Build Configuration
The build process can be customized using command-line options:

```bash
# Debug build (faster compilation, larger binary)
npx tauri build --debug

# Verbose output for troubleshooting
npx tauri build --verbose

# Skip bundling step
npx tauri build --no-bundle

# Custom configuration file
npx tauri build --config custom.tauri.conf.json
```

### Advanced Options
```bash
# Cross-compilation for different architecture
npx tauri build --target aarch64-unknown-linux-gnu

# Enable specific Rust features
npx tauri build --features feature1,feature2

# Use custom runner (alternative to cargo)
npx tauri build --runner custom-builder
```

## Database Configuration

### SQLite Integration
The desktop version uses embedded SQLite for local data storage with a Rust-based database manager. The database schema is automatically initialized when the application first runs - no separate setup is required.

**Key Features:**
- Offline-first architecture with local SQLite storage
- Rust-powered MCR parsing and optimization engines
- Complete data persistence without external dependencies
- Automatic database migration and schema updates

### Database Location
The SQLite database is automatically created in platform-appropriate locations:
- **Windows**: `%APPDATA%/mcr-compare-tool/mcr_compare_tool.db`
- **macOS**: `~/Library/Application Support/mcr-compare-tool/mcr_compare_tool.db`
- **Linux**: `~/.local/share/mcr-compare-tool/mcr_compare_tool.db`

## Output Files

After a successful build, you'll find the generated files in:

### Distribution Directory
```
src-tauri/target/release/bundle/
├── deb/           # Debian packages (.deb)
├── rpm/           # RPM packages (.rpm)
├── appimage/      # AppImage files (.AppImage)
├── msi/           # Windows installers (.msi)
└── dmg/           # macOS disk images (.dmg)
```

### Executable Files
```
src-tauri/target/release/
├── mcr-compare-tool       # Linux executable
├── mcr-compare-tool.exe   # Windows executable
└── mcr-compare-tool.app/  # macOS application bundle
```

## Installation & Distribution

### End Users
- **Windows**: Run the `.msi` installer or double-click the `.exe` file
- **macOS**: Mount the `.dmg` file and drag the app to Applications folder
- **Linux**: Install the `.deb` package with `dpkg -i` or the `.rpm` with `rpm -i`

### Portable Version
The compiled executables can be run directly without installation:
```bash
# Linux/macOS
./mcr-compare-tool

# Windows
mcr-compare-tool.exe
```

## Troubleshooting

### Common Issues

#### Build Failures
1. **Missing Rust targets**: Install required targets with `rustup target add <target>`
2. **System dependencies**: Install platform-specific build tools
3. **Memory issues**: Increase available memory or use `--release` flag

#### Runtime Issues
1. **Database errors**: Check SQLite database permissions and location
2. **File access**: Ensure application has necessary file system permissions
3. **Missing dependencies**: Install system-specific runtime libraries

### Debug Mode
For troubleshooting, use debug builds with verbose output:
```bash
npx tauri build --debug --verbose
```

### Log Files
Application logs are stored in:
- **Windows**: `%APPDATA%/MCR Compare Tool/logs/`
- **macOS**: `~/Library/Logs/MCR Compare Tool/`
- **Linux**: `~/.local/share/MCR Compare Tool/logs/`

## Performance Optimization

### Bundle Size
- Use `--release` flag for production builds
- Enable link-time optimization in `Cargo.toml`
- Consider splitting large JavaScript bundles

### Runtime Performance
- SQLite database optimization for large datasets
- Implement pagination for file listings
- Use web workers for CPU-intensive operations

## Security Considerations

### Code Signing
For distribution, especially on macOS and Windows, consider code signing:
```bash
# macOS (requires developer certificate)
npx tauri build --verbose

# Windows (requires code signing certificate)
npx tauri build --verbose
```

### Permissions
The application requests minimal permissions:
- File system access (for MCR files)
- Network access (disabled by default)
- System notifications (optional)

## Continuous Integration

### GitHub Actions Example
```yaml
name: Build Desktop App

on:
  push:
    tags:
      - 'v*'

jobs:
  build:
    strategy:
      matrix:
        platform: [ubuntu-latest, windows-latest, macos-latest]
    
    runs-on: ${{ matrix.platform }}
    
    steps:
      - uses: actions/checkout@v3
      - uses: actions/setup-node@v3
        with:
          node-version: '18'
      - uses: dtolnay/rust-toolchain@stable
      
      - name: Install dependencies
        run: npm install
      
      - name: Build application
        run: npm run tauri:build
      
      - name: Upload artifacts
        uses: actions/upload-artifact@v3
        with:
          name: app-${{ matrix.platform }}
          path: src-tauri/target/release/bundle/
```

---

## Quick Start Summary

```bash
# 1. Install dependencies
npm install

# 2. Test in development (SQLite database auto-created)
npm run tauri dev

# 3. Build for production
npm run build
npm run tauri build

# 4. Find your installers in:
# src-tauri/target/release/bundle/
```

## Architecture Overview

The desktop application features:
- **Frontend**: React + TypeScript + Vite with Tauri integration
- **Backend**: Rust with embedded SQLite database and comprehensive MCR processing
- **Offline Mode**: All functionality works without internet connection
- **Native Integration**: File system access, native dialogs, and OS-specific installers
- **Unified API**: Intelligent switching between Tauri commands (desktop) and HTTP calls (web)

The resulting application is a fully standalone MCR file analysis and optimization tool that works completely offline with native file system integration and comprehensive manufacturing control resource processing capabilities.