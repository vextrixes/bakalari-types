# bakalari-types
### cz🇨🇿

Rustové typy pro práci s daty z API Bakalářů.

Tato crate poskytuje modely a definice koncových bodů pro oblasti, jako jsou autentizace, docházka, události, domácí úkoly, známky, platby, předměty, suplování, výuka, rozvrhy a údaje o uživatelích. Jde o knihovnu typů; neobsahuje HTTP klienta.

---
### en🇬🇧

Rust types for working with data from the Bakaláři API.

The crate provides models and endpoint definitions for areas such as authentication, attendance, events, homework, marks, payments, subjects, substitutions, teaching, timetables, and user data. It is a types library; it does not provide an HTTP client.

# OpenAPI generation

To generate the OpenAPI schema run `cargo r --bin generate-open-api --features=OpenAPI -q`.\
The schema will be outputed as stdout output so you can redirect it in your shell.