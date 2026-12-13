const { contextBridge } = require('electron');

contextBridge.exposeInMainWorld('framecraftEnv', {
  isDesktop: true,
  platform: process.platform,
});
