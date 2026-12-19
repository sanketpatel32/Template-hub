# Backend Templates Hub

Choose a backend starter by language and framework. Each folder contains its own setup guide, example environment, tests and Dockerfile.

[![Templates Hub](https://img.shields.io/badge/Templates-Hub-1f6feb?style=for-the-badge&logo=github)](#backend-templates-hub)
[![License: MIT](https://img.shields.io/badge/License-MIT-2ea043?style=for-the-badge&logo=open-source-initiative&logoColor=white)](./LICENSE)
[![Contributions Welcome](https://img.shields.io/badge/Contributions-Welcome-orange?style=for-the-badge&logo=git&logoColor=white)](./CONTRIBUTING.md)

## Current Templates

| Language | Framework | Setup | Architecture |
| --- | --- | --- | --- |
| Go | Fiber | [fiber-go-backend](./fiber-go-backend/README.md) | [Fiber details](./fiber-go-backend/DETAILS.md) |
| Go | Gin | [gin-go-backend](./gin-go-backend/README.md) | [Gin details](./gin-go-backend/DETAILS.md) |
| Java | Spring Boot | [springboot-java-backend](./springboot-java-backend/README.md) | [Spring Boot details](./springboot-java-backend/DETAILS.md) |
| PHP | Laravel | [laravel-php-backend](./laravel-php-backend/README.md) | [Laravel details](./laravel-php-backend/DETAILS.md) |
| Python | Django | [django-python-backend](./django-python-backend/README.md) | [Django details](./django-python-backend/DETAILS.md) |
| Python | FastAPI | [fastapi-python-backend](./fastapi-python-backend/README.md) | [FastAPI details](./fastapi-python-backend/DETAILS.md) |
| Python | Flask | [flask-python-backend](./flask-python-backend/README.md) | [Flask details](./flask-python-backend/DETAILS.md) |
| Rust | Actix Web | [actix-rust-backend](./actix-rust-backend/README.md) | [Actix Web details](./actix-rust-backend/DETAILS.md) |
| Rust | Axum | [axum-rust-backend](./axum-rust-backend/README.md) | [Axum details](./axum-rust-backend/DETAILS.md) |
| TypeScript (Bun) | Express | [express-ts-bun-backend](./express-ts-bun-backend/README.md) | [Express details](./express-ts-bun-backend/DETAILS.md) |
| TypeScript (Bun) | Fastify | [fastify-ts-bun-backend](./fastify-ts-bun-backend/README.md) | [Fastify details](./fastify-ts-bun-backend/DETAILS.md) |
| TypeScript (Bun) | Hono | [hono-ts-bun-backend](./hono-ts-bun-backend/README.md) | [Hono details](./hono-ts-bun-backend/DETAILS.md) |
| TypeScript (Bun) | NestJS | [nest-ts-bun-backend](./nest-ts-bun-backend/README.md) | [NestJS details](./nest-ts-bun-backend/DETAILS.md) |

## Quick Start

1. Choose a template folder from the catalog.
2. Open that template's `README.md`.
3. Run that template's install and start commands.

Example (Express template):

```bash
cd express-ts-bun-backend
bun install
cp .env.example .env
bun run dev
```

## Contribution

- Open an issue/discussion first for major additions or structural changes.
- Add or update a self-contained template folder.
- Update the template catalog table in this root `README.MD`.
- Open a pull request with a concise summary and verification notes.

Details:
- Contribution guide: [CONTRIBUTING.md](./CONTRIBUTING.md)
- Community standards: [CODE_OF_CONDUCT.md](./CODE_OF_CONDUCT.md)

## License

Distributed under the MIT License. See [LICENSE](./LICENSE).
