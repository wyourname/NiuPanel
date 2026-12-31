export const PYTHON_MIRRORS = [
  { name: '官方源', url: 'https://pypi.org/simple' },
  { name: '清华源', url: 'https://pypi.tuna.tsinghua.edu.cn/simple' },
  { name: '阿里源', url: 'https://mirrors.aliyun.com/pypi/simple' },
  { name: '腾讯源', url: 'https://mirrors.cloud.tencent.com/pypi/simple' },
  { name: '豆瓣源', url: 'https://pypi.douban.com/simple' },
]

export const PYTHON_RUNTIME_MIRRORS = [
  { name: '官方源', url: 'https://github.com/astral-sh/python-build-standalone/releases/download/' },
  { name: 'gh-proxy (推荐)', url: 'https://gh-proxy.com/https://github.com/astral-sh/python-build-standalone/releases/download/' },
]

export const UV_PYTHON_MIRRORS = PYTHON_RUNTIME_MIRRORS

export const NODE_MIRRORS = [
  { name: '官方源', url: 'https://registry.npmjs.org/' },
  { name: '淘宝源', url: 'https://registry.npmmirror.com/' },
  { name: '腾讯源', url: 'https://mirrors.cloud.tencent.com/npm/' },
]

export const SHELL_MIRRORS = [
  { name: '官方源', url: 'https://deb.debian.org/debian' },
  { name: '清华源', url: 'https://mirrors.tuna.tsinghua.edu.cn/debian' },
  { name: '阿里源', url: 'https://mirrors.aliyun.com/debian' },
  { name: '中科大源', url: 'https://mirrors.ustc.edu.cn/debian' },
  { name: '华为源', url: 'https://repo.huaweicloud.com/debian' },
  { name: '腾讯源', url: 'https://mirrors.cloud.tencent.com/debian' },
]

export const NODE_DIST_MIRRORS = [
  { name: '官方源', url: 'https://nodejs.org/dist/' },
  { name: '中科大源', url: 'https://mirrors.ustc.edu.cn/node/' },
  { name: '清华源', url: 'https://mirrors.tuna.tsinghua.edu.cn/nodejs-release/' },
]
