const auth = process.env.AUTH_URL;

export default {
  '/api': {
    target: process.env.API_URL ?? 'http://127.0.0.1:3000',
    pathRewrite: { '^/api': '' },
    changeOrigin: true,
  },
  ...(auth && {
    '/auth': {
      target: auth,
      pathRewrite: { '^/auth': '/api/auth' },
      changeOrigin: true,
      headers: { origin: new URL(auth).origin },
    },
  }),
};
