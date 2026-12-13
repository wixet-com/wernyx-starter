// Runs BEFORE Angular starts: if we waited for Angular, the page would paint light for a
// moment and then jump to dark. Same logic as WxTheme and detectLocale in @wernyx/ui
// (same localStorage keys).
(function () {
  var theme = null;
  var locale = null;
  try {
    theme = localStorage.getItem('wx-theme');
    locale = localStorage.getItem('wx-locale');
  } catch (e) {}
  if (theme !== 'dark' && theme !== 'light') {
    theme = matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  }
  document.documentElement.dataset.theme = theme;
  if (locale !== 'es' && locale !== 'en') {
    var languages = navigator.languages || [];
    locale = 'en';
    for (var i = 0; i < languages.length; i++) {
      var base = String(languages[i]).toLowerCase().split('-')[0];
      if (base === 'es' || base === 'en') {
        locale = base;
        break;
      }
    }
  }
  document.documentElement.lang = locale;
})();
