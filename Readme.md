# DTC-STORE-BACKEND

## 生成Entities
```shell
sea-orm-cli generate entity \
--database-url postgres://user:password@localhost:5432/dtc_database \
--output-dir src/entities \
--with-serde both \
--verbose
```