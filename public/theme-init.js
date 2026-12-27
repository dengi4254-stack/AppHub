// Ранняя установка темы до загрузки Svelte и настроек из Rust-бэкенда.
// Нужна только чтобы избежать вспышки светлой темы при тёмной системной/сохранённой.
(function () {
  try {
    var saved = JSON.parse(localStorage.getItem('apphub.settings') || 'null');
    var pref = saved && saved.theme ? saved.theme : 'system';
    var dark =
      pref === 'dark' ||
      (pref === 'system' &&
        typeof window.matchMedia === 'function' &&
        window.matchMedia('(prefers-color-scheme: dark)').matches);
    document.documentElement.dataset.theme = dark ? 'dark' : 'light';
    document.documentElement.style.colorScheme = dark ? 'dark' : 'light';
  } catch (_) {
    // localStorage может быть недоступен — останется тема по умолчанию.
  }
})();
