import type { App } from 'vue'

export default {
    install(app: App) {
        app.directive('no-context-menu', {
            mounted(el: HTMLElement) {
                el.addEventListener('contextmenu', (e) => {
                    e.preventDefault()
                })
            }
        })
    }
}