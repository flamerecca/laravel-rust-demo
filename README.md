<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## 已實作的 API

規格位於 `docs/API` 與 `docs/mahjong`，路徑皆在 `/api` 之下，完整清單請執行 `laravel route:list`。

| 類別 | 路徑 |
| :--- | :--- |
| 數字判斷 | `/is-prime`、`/gcd`、`/is-power-of-two`、`/is-power-of-three`、`/is-power-of-four`、`/leap-year`、`/three-divisors` |
| 羅馬數字 | `/convert-to-roman`、`/roman-convert-to-integer` |
| 陣列與字串 | `/shuffle`、`/transform-array-by-parity`、`/valid-parentheses`、`/v2/fizzbuzz` |
| 日期 | `/v3/day-of-the-week` |
| 外部 API | `/first-bad-version`、`/slow-order` |
| 上傳與連署 | `/submissions`、`/signatures` |
| 資源 | `/customers`、`/short-urls`、`/domain-owners` |
| 事件 | `/orders/{order}/shipped` |
| 台式麻將 | `/mahjong/v6/check-winning`、`/mahjong/v6/analyze-discard` |

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

If you discover a security vulnerability within Laravel, please send an e-mail to Taylor Otwell via [taylor@laravel.com](mailto:taylor@laravel.com). All security vulnerabilities will be promptly addressed.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
