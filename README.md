# Organizador de Contas (Dofus 3)

Organizador de multi-conta para o **Dofus 3**, para Windows e macOS. Ele encontra sozinho as janelas abertas do jogo e permite trocar de personagem com uma tecla (**F1 a F8**), por uma barra flutuante ou pela bandeja do sistema.

> O app **só troca o foco das janelas**. Ele não envia teclas nem cliques ao jogo, não repete comandos entre janelas e não lê a memória nem a rede do cliente. A ideia é ficar do mesmo lado das regras da Ankama que os "organizers" já conhecidos.

## Funcionalidades

- **Detecção automática** das janelas do Dofus. O nome e a classe do personagem são lidos do título da janela (`Nome - Classe - versão - Release`).
- **Atalhos globais e exclusivos**: F1 a F8 por padrão, com qualquer tecla ou combinação configurável, além de atalhos de próxima e anterior conta. Enquanto o app está aberto, as teclas só funcionam para ele. Também há a opção de ativá-las só quando uma janela do Dofus está em foco.
- **Pausar atalhos** pelo app ou pela bandeja, para devolver as teclas aos outros programas.
- **Três modos de ordenação**:
  - **Manual**: arrastar as contas na lista.
  - **Iniciativa**: ordena pela iniciativa informada em cada conta.
  - **Combate**: aprende a ordem sozinho pela sequência de turnos.
- **Indicador de turno**: destaca a conta da vez quando a janela dela pisca no início do turno.
- **Foco automático no turno**: opcional, traz para frente a conta da vez.
- **Barra flutuante** sempre no topo, com um botão por conta. Pode ser arrastada, ficar na horizontal ou vertical e ter a opacidade ajustada.
- **Bandeja do sistema**: lista das contas, pausar atalhos, mostrar ou ocultar a barra. Fechar a janela mantém o app rodando.
- **Iniciar com o sistema**: opcional, vem desligado e abre minimizado na bandeja.
- **Instância única**: abrir o app de novo só traz a janela já aberta para frente.

### Detecção de turno

Ative no Dofus a notificação de início de turno. Quando chega a vez de um personagem, o jogo faz a janela dele piscar na barra de tarefas, e o app usa esse sinal para três coisas:

- destacar a conta da vez;
- focar a conta da vez, se a opção estiver ligada;
- no modo **Combate**, montar a ordem da rodada. Na rodada seguinte, quando um personagem joga de novo, a lista é reorganizada. A janela que já está em foco não pisca, então o app considera que quem estava em foco jogou o turno anterior.

Limitações:

- Funciona só no Windows por enquanto.
- Se o jogo também piscar a janela por outros motivos, como mensagem privada, isso conta como turno.

## Desenvolvimento

O app usa [Tauri 2](https://tauri.app) (Rust) e uma interface em Svelte 5 com TypeScript.

### Requisitos

- [Node.js](https://nodejs.org) 20 ou mais recente
- [Rust](https://rustup.rs) estável
- **Windows**: Visual Studio Build Tools com a carga "Desenvolvimento para desktop com C++" e o WebView2, que já vem no Windows 11
- **macOS**: Xcode Command Line Tools (`xcode-select --install`)

> Não deixe o projeto dentro de uma pasta sincronizada, como Google Drive ou OneDrive: o `npm install` falha e a compilação gera vários GB.

### Comandos

```bash
npm install
npm run tauri dev      # roda em modo desenvolvimento
npm run tauri build    # gera o instalador em src-tauri/target/release/bundle/
npm run check          # checagem de tipos da interface
cd src-tauri && cargo test
```

O build de cada sistema precisa ser feito nele: o `.exe` no Windows e o `.dmg`/`.app` no Mac.

### Executável e instalador

`npm run tauri build` gera:

| Sistema | Arquivo | Para quê |
|---|---|---|
| Windows | `src-tauri/target/release/Organizador de Contas.exe` | Executável portátil: um arquivo só, roda sem instalar (precisa do WebView2, que já vem no Windows 11) |
| Windows | `src-tauri/target/release/bundle/nsis/Organizador de Contas_<versão>_x64-setup.exe` | Instalador em português: atalho no menu Iniciar e desinstalador, sem pedir administrador |
| macOS | `src-tauri/target/release/bundle/dmg/*.dmg` e `bundle/macos/*.app` | App para arrastar até Aplicativos |

O app não tem assinatura de código. Na primeira execução, o Windows SmartScreen pode avisar ("Mais informações" → "Executar assim mesmo"). No macOS, o Gatekeeper pede para abrir pelo menu de contexto (botão direito → Abrir).

### Identidade visual

Os ícones e as imagens do instalador saem de `scripts/brand.mjs`. Para gerar tudo de novo depois de mudar o desenho:

```bash
npm run brand
```

O script gera:

- `branding/icon.svg`: a versão detalhada do ícone, usada a partir de 48 px.
- `branding/icon-small.svg`: a versão simplificada, para 16 a 32 px, usada na barra de tarefas e na bandeja.
- Os ícones do app: `.ico` com cada tamanho na versão certa, `.icns`, PNGs e o ícone da bandeja.
- As imagens do instalador NSIS (`src-tauri/installer/*.bmp`) e o logo da interface (`src/assets/logo.svg`).

## Estrutura

```
scripts/brand.mjs         Gera ícones, logo e imagens do instalador
branding/                 Fontes (SVG) e prévias da identidade visual
src/                      Interface (Svelte)
  App.svelte              Janela principal: lista, ordenação, status
  lib/Overlay.svelte      Barra flutuante
  lib/Settings.svelte     Configurações
  lib/HotkeyInput.svelte  Captura de atalho
  lib/api.ts              Tipos e chamadas ao backend
src-tauri/src/            Backend (Rust)
  platform/win.rs         Windows: listar e focar janelas, detecção de turno
  platform/mac.rs         macOS (em desenvolvimento)
  watcher.rs              Laço que acompanha janelas, foco, atalhos e barra
  hotkeys.rs              Registro dos atalhos globais
  turns.rs                Turno da vez e aprendizado da ordem no combate
  state.rs                Estado do app e ordenação das contas
  config.rs               Configuração salva em disco
  overlay.rs, tray.rs     Barra flutuante e bandeja
  autostart.rs            Iniciar com o sistema
```

A configuração fica em:

- **Windows**: `%APPDATA%\dev.local.organizador-contas\config.json`
- **macOS**: `~/Library/Application Support/dev.local.organizador-contas/config.json`

## Situação

| Plataforma | Estado |
|---|---|
| Windows | Funcional |
| macOS | Em desenvolvimento: o app abre, mas ainda não encontra as janelas. Usará a permissão de Acessibilidade. |

Este projeto não tem ligação com a Ankama. Dofus é marca registrada da Ankama.
