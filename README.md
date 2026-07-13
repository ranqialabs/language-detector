# language-detector

Cloudflare Worker serverless, escrito em Rust, que detecta o idioma de um texto.
Você manda uma string, ele responde qual língua é — com nível de confiança.

Usa a lib [`whatlang`](https://github.com/greyblake/whatlang-rs) para a detecção,
compilado para WebAssembly e servido na edge da Cloudflare.

## API

### `GET /?text=<texto>`

Detecta o idioma do `text` passado na query string.

**Exemplo**

```sh
curl "https://language-detector.ranqia.workers.dev/?text=Bom dia, como você está?"
```

**Resposta** (`200 OK`)

```json
{
  "lang": "por",
  "script": "Latin",
  "confidence": 0.6735248759351894,
  "is_reliable": false
}
```

| Campo         | Tipo    | Descrição                                                      |
| ------------- | ------- | -------------------------------------------------------------- |
| `lang`        | string  | Código ISO 639-3 do idioma (`por`, `eng`, `spa`, ...)          |
| `script`      | string  | Sistema de escrita detectado (`Latin`, `Cyrillic`, ...)        |
| `confidence`  | number  | Confiança da detecção, de 0 a 1                                |
| `is_reliable` | boolean | `true` se o whatlang considera o resultado confiável           |

**Erros**

| Status | Quando                                            |
| ------ | ------------------------------------------------- |
| `400`  | Falta o parâmetro `text` ou está vazio            |
| `405`  | Método diferente de `GET`                         |
| `422`  | Não foi possível detectar o idioma (ex.: símbolos)|

## Desenvolvimento local

Requer [Rust](https://rustup.rs/), Node/npm e o target Wasm:

```sh
rustup target add wasm32-unknown-unknown
npx wrangler dev
```

O Worker sobe em `http://localhost:8787`.

## Deploy

O deploy roda automaticamente via [Cloudflare Workers Builds](https://developers.cloudflare.com/workers/ci-cd/builds/)
a cada push na `main`. O ambiente de CI não vem com Rust, então `build.sh`
instala a toolchain antes de compilar.

Para deployar manualmente da sua máquina:

```sh
npx wrangler deploy
```

## Como funciona

O código Rust (`src/lib.rs`) compila para um módulo WebAssembly via
[`worker-build`](https://github.com/cloudflare/workers-rs). A Cloudflare gera
um shim JavaScript (`build/worker/shim.mjs`) que carrega esse Wasm e chama o
handler `fetch` a cada requisição HTTP.
```
