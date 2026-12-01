(() => {
  let token
  let es
  let attempt = 0
  let pending
  const schedule = () => {
    clearTimeout(pending)
    pending = setTimeout(monitor, Math.min(50 * Math.pow(1.05, attempt++), 5000))
  }
  const monitor = () => {
    es = new EventSource('/livereload')
    es.addEventListener('token', ev => {
      attempt = 0
      if (!token) {
        token = ev.data
      } else if (token !== ev.data) {
        es.close()
        location.reload()
      }
    })
    es.addEventListener('error', () => {
      es.close()
      schedule()
    })
  }
  addEventListener('beforeunload', () => es.close())
  monitor()
})()
