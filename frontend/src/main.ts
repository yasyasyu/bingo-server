import { createApp } from 'vue'
import App from './App.vue'
// フォントは dist に同梱する (当日はインターネットにつながないため)
// 見出し: Cinzel / 本文・数字: Montserrat (どちらも SIL Open Font License)
import '@fontsource/cinzel/latin-700.css'
import '@fontsource/montserrat/latin-500.css'
import '@fontsource/montserrat/latin-700.css'
import '@fontsource/montserrat/latin-800.css'
import router from './router'

const app = createApp(App)
app.use(router)
app.mount('#app')
