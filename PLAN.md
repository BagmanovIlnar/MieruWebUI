# План: веб-панель управления пользователями mieru (MieruWebUI)

## Контекст

- Целевой протокол — **[mieru](https://github.com/enfein/mieru)** (сервер `mita`, клиент `mieru`). У mita нет встроенного веб-UI.
- **Пользователи в SQLite**; при **создании, изменении и удалении** пользователя backend **сразу** применяет полный список users в `mita` (`apply config` + `reload`); **один администратор** панели.

## Архитектура

```mermaid
flowchart TB
    subgraph frontend [Frontend Vue3]
        Login[Страница входа]
        Users[Список пользователей]
        UserDetail[Карточка пользователя]
        QRConn[QR подключения]
        QRSub[QR подписки]
    end

    subgraph backend [Backend Rust axum]
        Auth[JWT middleware]
        UserAPI[User CRUD API]
        SettingsAPI[Server settings API]
        MitaSync[Mita sync service]
        SubAPI[Public subscription endpoint]
        Swagger[Swagger UI /swagger]
    end

    subgraph mita [mita daemon]
        MitaCLI[mita apply config + reload]
    end

    subgraph storage [SQLite]
        UsersTable[proxy_users]
        SettingsTable[server_settings]
        AdminTable[admin_credentials]
    end

    Login --> Auth
    Users --> UserAPI
    UserDetail --> UserAPI
    QRConn --> UserAPI
    QRSub --> SubAPI
    UserAPI --> MitaSync
    SettingsAPI --> MitaSync
    MitaSync --> UsersTable
    MitaSync --> SettingsTable
    MitaSync --> MitaCLI
    UserAPI --> Auth
    SettingsAPI --> Auth
    UserAPI --> UsersTable
    SettingsAPI --> SettingsTable
    Auth --> AdminTable
    SubAPI --> UsersTable
    SubAPI --> SettingsTable
```

## Структура проекта

```
MieruWebUI/
├── backend/
│   ├── Cargo.toml
│   ├── migrations/
│   └── src/
│       ├── main.rs
│       ├── config.rs
│       ├── db/
│       ├── auth/
│       ├── models/
│       ├── routes/
│       ├── mieru/
│       └── mita/
├── frontend/
│   ├── package.json
│   ├── vite.config.ts
│   └── src/
│       ├── main.ts
│       ├── App.vue
│       ├── router/
│       ├── api/
│       ├── views/
│       └── components/
├── .env.example
├── PLAN.md
└── README.md
```

## Backend (Rust)

| Компонент | Библиотека |
|-----------|------------|
| HTTP | `axum` |
| БД | `sqlx` + SQLite |
| Auth | `jsonwebtoken` + `argon2` |
| OpenAPI | `utoipa` + `utoipa-swagger-ui` |
| Конфиг | `dotenvy` |
| CORS | `tower-http` |

### API

**Аутентификация:**
- `POST /api/auth/login`
- `GET /api/auth/me`

**Пользователи** (JWT; авто-sync в mita):
- `GET /api/users`
- `POST /api/users`
- `GET /api/users/{id}`
- `PUT /api/users/{id}`
- `DELETE /api/users/{id}`

**Настройки сервера** (JWT):
- `GET /api/settings`
- `PUT /api/settings`

**Mita:**
- `GET /api/mita/status`
- `GET /api/mita/export`

**Подписка** (публичный):
- `GET /api/subscribe/{token}`

**Swagger:**
- `GET /swagger`
- `GET /api-docs/openapi.json`

## Frontend (Vue 3 + Vite + TypeScript)

| Компонент | Библиотека |
|-----------|------------|
| Фреймворк | Vue 3 (Composition API) |
| Сборщик | Vite |
| Роутинг | vue-router |
| HTTP | axios |
| QR-коды | qrcode.vue |
| Стили | Tailwind CSS |

## Запуск

```bash
# Backend
cd backend && cargo run

# Frontend (dev)
cd frontend && npm install && npm run dev
```
