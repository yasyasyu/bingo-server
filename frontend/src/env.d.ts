/// <reference types="vite/client" />

interface ImportMetaEnv {
    /** API の基準 URL (省略時は '/api')。別のホストのバックエンドを使うときだけ設定する */
    readonly VITE_API_BASE?: string
}

interface ImportMeta {
    readonly env: ImportMetaEnv
}
