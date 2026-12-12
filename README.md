# docklet-ext-mock-data

[Docklet](https://github.com/SliverKeigo/docklet-app) 的可选 **测试数据生成器（Mock Data）** 扩展（纯 Rust 实现，零运行期依赖，单文件 < 500 KB）。预编译发布覆盖 macOS（`arm64` / `x64`）、Linux（`x64`）与 Windows（`x64`）。

## 功能特性

- **语义感知的智慧数据生成**（表右键 →「生成测试数据 SQL…」或 `⌘P`）：结合列名语义（`id` / `uuid` / `email` / `phone` / `name` / `status` / `price` / `amount` / `date` / `timestamp` / `bool` / `json` 等）与列类型、长度/精度约束（如 `VARCHAR(n)`、`NUMBER(p,s)`）生成贴近业务的合法测试值。
- **五方言防注入安全转义**：自动适配 Oracle、PostgreSQL、MySQL / MariaDB、SQL Server（`[方括号]` / `N'...'` / `0x` / `UNIQUEIDENTIFIER` / `BIT` / `MONEY` / `DATETIME2`）与 SQLite 的标识符引号、日期时间与布尔字面量格式，防止 SQL 语法破坏。
- **确定性可重现**：内置确定性 SplitMix64 伪随机数生成器，支持自定义生成行数（10 / 20 / 50 / 100）、可空列 `NULL` 比例与随机种子；生成的 `INSERT` 脚本不会直接写入数据库，支持一键在 Docklet 新建查询中打开审阅或导出 `.sql` 文件。

## 安装

在 Docklet 的 **设置 → 扩展** 中找到「测试数据生成器 (Mock Data)」点击手动安装即可（永不静默自动下载），或本地构建后选择 **从本地目录安装…**。

## 本地开发与测试

```sh
cargo test
cargo build --release
mkdir -p dist/mock-data
cp target/release/docklet-ext-mock-data manifest.json dist/mock-data/
```

## 发布

同步更新 `Cargo.toml` 与 `manifest.json` 中的 `version`，推送后打 tag `v<version>`。GitHub Actions 会交叉构建四平台安装包并连同 `extension.json` 发布到 Releases。

## License

[MIT](./LICENSE)
