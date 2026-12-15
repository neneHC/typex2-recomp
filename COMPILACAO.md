# Guia de Compilação — Type X2 Recomp (Ferramentas + Launcher)

Este guia ensina passo a passo como compilar o fork **`neneHC/typex2-recomp`**, tanto as **ferramentas / runtime** (`x2recomp`, `x2-player`, `arc`, `fxdump`, `kofarc`, `shadertest`) quanto o **Launcher** (app gráfico feito em Tauri).

> **Observação:** nenhum jogo ou arquivo com direitos autorais está incluído no repositório. Você precisa dos seus próprios arquivos de jogo (`game.exe` / `launcher.exe`) para recompilar e jogar.

---

## 1. Clonar o repositório

```sh
git clone https://github.com/neneHC/typex2-recomp.git
cd typex2-recomp
```

---

## 2. Instalar as dependências do sistema

### Linux (Ubuntu 24.04+ / Debian)

```sh
sudo apt-get update
sudo apt-get install -y \
  git cmake ninja-build clang pkg-config patchelf \
  libvulkan-dev \
  libavformat-dev libavcodec-dev libswscale-dev libswresample-dev libavutil-dev \
  libx11-dev libxext-dev libxrandr-dev libxcursor-dev libxi-dev libxss-dev libxfixes-dev libxtst-dev \
  libxkbcommon-dev libwayland-dev wayland-protocols libegl1-mesa-dev libgl1-mesa-dev \
  libasound2-dev libpulse-dev libudev-dev libdbus-1-dev
```

*(O SDL3 é baixado e compilado automaticamente pelo CMake se não estiver instalado no sistema. O Capstone 5.0.1 também é baixado automaticamente usando `-DX2_FETCH_CAPSTONE=ON`.)*

Para compilar o **Launcher (Tauri)** no Linux, instale também as bibliotecas do WebKitGTK:

```sh
sudo apt-get install -y \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libssl-dev
```

### macOS (Apple Silicon / Intel)

```sh
brew install capstone sdl3 ffmpeg ninja pkg-config cmake
```

### Windows (MSYS2 CLANG64)

No terminal **MSYS2 CLANG64**:

```sh
pacman -S --needed \
  mingw-w64-clang-x86_64-clang mingw-w64-clang-x86_64-cmake mingw-w64-clang-x86_64-ninja \
  mingw-w64-clang-x86_64-pkgconf mingw-w64-clang-x86_64-sdl3 mingw-w64-clang-x86_64-ffmpeg \
  mingw-w64-clang-x86_64-capstone mingw-w64-clang-x86_64-vulkan-loader \
  mingw-w64-clang-x86_64-vulkan-headers git
```

---

## 3. Compilar as ferramentas e o runtime

### Configuração padrão (recomendada)

```sh
cmake -S . -B build -G Ninja -DX2_FETCH_CAPSTONE=ON
cmake --build build
```

No Linux, se quiser usar `clang` explicitamente (igual ao CI):

```sh
cmake -S . -B build -G Ninja \
  -DCMAKE_C_COMPILER=clang \
  -DCMAKE_CXX_COMPILER=clang++ \
  -DX2_FETCH_CAPSTONE=ON
cmake --build build
```

### Configuração otimizada para o próprio hardware (opcional)

Para gerar binários otimizados especificamente para o processador da máquina onde está compilando e garantir o Vulkan ativado no Linux:

```sh
cmake -S . -B build -G Ninja \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_C_FLAGS_RELEASE="-O3 -DNDEBUG -march=native -mtune=native" \
  -DCMAKE_CXX_FLAGS_RELEASE="-O3 -DNDEBUG -march=native -mtune=native" \
  -DX2_FETCH_CAPSTONE=ON \
  -DX2_DESKTOP_VULKAN=ON
cmake --build build
```

> **Dica (Linux):** se o CMake reclamar que `XTEST` não foi encontrado ao configurar o SDL3, instale `libxtst-dev` ou adicione `-DSDL_X11_XTEST=OFF` ao comando `cmake`.

### O que é gerado em `build/`

Ao final da compilação, você terá:

- `build/recompiler/x2recomp` — recompilador estático (converte `game.exe` / `launcher.exe` em código C)
- `build/x2-player` — runtime/player que carrega os jogos recompilados pelo launcher
- `build/tools/arc` — extrator de `gamediskimg.arc`
- `build/tools/kofarc` — extrator/listador de `media.kof` (KOF XIII)
- `build/tools/fxdump` — inspetor de efeitos D3DX compilados
- `build/tools/shadertest` — testador offline de tradução de shaders

Para testar se compilou corretamente:

```sh
./build/recompiler/x2recomp --help
```

---

## 4. Compilar e rodar o Launcher (Tauri)

O launcher fica na pasta `launcher/` e combina **Rust** (back end Tauri) + **Node.js / React** (front end).

### Pré-requisitos do Launcher

1. **Node.js** (versão 20+ / recomendado 24 LTS) e `npm`
   - Verifique com: `node -v` e `npm -v`
2. **Rust** (`rustup` / `cargo`)
   - Instale em <https://rustup.rs> ou com:
     ```sh
     curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
     ```
   - Verifique com: `rustc --version` e `cargo --version`

### Instalar as dependências do front end

```sh
cd launcher
npm install
```

### Opção A — Rodar em modo desenvolvimento (mais rápido)

O modo dev usa diretamente o `build/recompiler/x2recomp` e o `build/x2-player` que você compilou no passo 3:

```sh
npm run tauri dev
```

### Opção B — Gerar o executável / instalador completo (Release)

Primeiro, volte para a raiz do repositório e empacote o **kit** (ferramentas + bibliotecas + fontes do runtime) para dentro do launcher:

```sh
cd ..
launcher/scripts/stage-kit.sh build
```

Depois, gere o build final do launcher:

```sh
cd launcher
npx tauri build --config src-tauri/tauri.release.conf.json
```

O aplicativo/instalador final ficará em `launcher/src-tauri/target/release/bundle/`.

### Verificações opcionais do front end

```sh
cd launcher
npm run check   # verifica TypeScript, ESLint e traduções (i18n)
npm run build   # testa o build apenas da interface web
```

---

## 5. Como compilar e rodar um jogo sem o Launcher (opcional)

Se preferir usar direto pelo terminal em vez do launcher:

```sh
# 1. Recompila o executável do jogo para código C
build/recompiler/x2recomp "<pasta do jogo>/game.exe" games/kof12/gen

# 2. Compila o executável nativo do jogo (ex.: build/x2-kof12)
cmake -S . -B build && cmake --build build

# 3. Executa o jogo
build/x2-kof12 "<pasta do jogo>"
```

*(Para KOF '98 UM, passe `launcher.exe` em vez de `game.exe`. Para forçar OpenGL em vez de Vulkan, use `X2_RENDERER=gl` antes do comando.)*

---

## 6. Problemas comuns

| Erro | Solução |
|---|---|
| `capstone >= 5.0 not found` | Adicione `-DX2_FETCH_CAPSTONE=ON` ao comando `cmake`. |
| `Couldn't find dependency package for XTEST` | Instale `libxtst-dev` ou passe `-DSDL_X11_XTEST=OFF` ao `cmake`. |
| `libavcodec.so.XX => not found` ao rodar `x2-player` | O `build/` foi copiado de outro PC ou feito antes de atualizar o sistema. Apague a pasta `build/` (`rm -rf build`) e reconfigure/recompile do zero. |
| `Vulkan` desativado no Linux | Instale `libvulkan-dev` e configure com `-DX2_DESKTOP_VULKAN=ON`. |
| `tauri dev` não encontra `x2recomp` ou `x2-player` | Confirme que o passo 3 terminou sem erros e que a pasta `build/` está na raiz do repositório. |
| `npm run tauri build` falha no Linux | Confira se `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev` e `libssl-dev` estão instalados. |
| Recompilar após alterar o código | Se mudar apenas `runtime/` ou `recompiler/`, basta rodar `cmake --build build`. Se mudar opções do CMake, reconfigure antes. |
