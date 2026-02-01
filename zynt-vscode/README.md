# Zynt VS Code Extension

Syntax highlighting for the Zynt programming language.

## Features

- Syntax highlighting for `.zy` and `.zynt` files
- Keywords, operators, built-in functions
- Auto-closing brackets and quotes
- Comment toggling

## Installation

### From VSIX (Local)
```bash
cd zynt-vscode
npm install -g @vscode/vsce
vsce package
code --install-extension zynt-0.1.0.vsix
```

### From Source
1. Copy the `zynt-vscode` folder to `~/.vscode/extensions/`
2. Restart VS Code

## Syntax Highlighting

The extension highlights:
- **Keywords**: `let`, `fn`, `if`, `else`, `while`, `for`, `return`
- **Operators**: `|>`, `=>`, `&&`, `||`, `+=`, etc.
- **Built-ins**: `print`, `map`, `filter`, `reduce`, etc.
- **Constants**: `true`, `false`, `null`
- **Strings**: `"hello"`
- **Numbers**: `42`, `3.14`
- **Comments**: `// comment`

## License

MIT
