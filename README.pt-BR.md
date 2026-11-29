<p align="center">
  <img src="docs/assets/header.pt-BR.svg" alt="Claudock: todas as sessões do Claude Code num relance, com notificações quando uma termina ou precisa de você" width="100%">
</p>

<h1 align="center">Claudock</h1>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <b>Português</b> ·
  <a href="README.zh-CN.md">简体中文</a>
</p>

<p align="center">
  <b>Todas as sessões do Claude Code no seu computador, num relance.</b><br>
  Um pequeno app de bandeja para Windows que lista as sessões do Claude Code abertas nos seus
  terminais, em todas as suas contas e pastas de configuração, no Windows e no WSL, e avisa na
  hora quando uma termina ou para para te perguntar algo.
</p>

<p align="center">
  <a href="https://github.com/mathis-emaille/claudock/releases/latest">Baixar</a> ·
  <a href="#recursos">Recursos</a> ·
  <a href="#compilar-a-partir-do-código-fonte">Compilar</a> ·
  <a href="docs/">Documentação</a> ·
  <a href="#apoiar">Apoiar</a>
</p>

<p align="center">
  <a href="https://github.com/mathis-emaille/claudock/releases/latest"><img src="https://img.shields.io/github/v/release/mathis-emaille/claudock?label=release" alt="Latest release"></a>
  <a href="https://github.com/mathis-emaille/claudock/releases"><img src="https://img.shields.io/github/downloads/mathis-emaille/claudock/total" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows&logoColor=white" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="License AGPL-3.0"></a>
  <a href="https://paypal.me/MathisEma"><img src="https://img.shields.io/badge/PayPal-Apoiar%20o%20projeto-00457C?logo=paypal&logoColor=white" alt="Apoiar no PayPal"></a>
</p>

---

## Recursos

- **Todas as sessões numa lista**: em andamento, esperando por você ou concluídas, com o título da
  sessão, a pasta, há quanto tempo está nesse estado e uma prévia da última resposta do Claude.
- **Avisado quando importa**: uma notificação nativa quando uma sessão termina (com quanto tempo
  ela trabalhou), e uma notificação que fica na tela quando o Claude para para fazer uma pergunta,
  pedir uma permissão ou aprovar um plano. Sons curtos e suaves, que você pode desligar.
- **Windows e WSL**: as sessões são encontradas quer o Claude Code rode no Windows ou em qualquer
  distro WSL, sem nada para configurar.
- **Vá direto ao terminal**: clique numa sessão para trazer a aba do Windows Terminal para a
  frente. Clique direito para mais: copiar o comando de retomada, abrir a pasta ou o VS Code,
  renomear, fixar, silenciar ou ocultar.
- **Widget na barra de tarefas**: uma barra fina sempre visível para pôr sobre a barra de tarefas,
  ou um pequeno cartão, que se expande ao passar o mouse para mostrar os detalhes. Tamanho,
  posição, cores e conteúdo são ajustáveis.
- **Leve e privado**: poucos MB, sem conta, sem nuvem. Só lê os arquivos que o Claude Code já
  grava no seu disco. Atualiza sozinho.

## Instalação

Baixe `Claudock_x.y.z_x64-setup.exe` da
[versão mais recente](https://github.com/mathis-emaille/claudock/releases/latest) e execute.

Requisitos: Windows 10 ou 11, e [Claude Code](https://docs.claude.com/en/docs/claude-code) no
Windows ou no WSL. O app se atualiza sozinho. Disponível em inglês, francês, espanhol, alemão, português e chinês.

## Como funciona

O Claude Code mantém um pequeno arquivo JSON por sessão com o seu status (`busy`, `idle`,
`waiting`...). O Claudock lê esses arquivos em cada pasta de configuração que encontra, descarta
aqueles cujo processo já terminou e acompanha as mudanças de status para enviar notificações. Nada
é enviado ao Claude, e o próprio Claude Code nunca é modificado.

Mais em [`docs/architecture.md`](docs/architecture.md).

## Compilar a partir do código-fonte

```
src/          Interface (HTML, CSS and JavaScript, no build step)
src-tauri/    Desktop app (Tauri 2, Rust)
docs/         Technical documentation
```

Requisitos (Windows): Rust (toolchain MSVC), Node 20+ e as ferramentas de build C++ do Visual
Studio.

```powershell
npm install
npm run dev       # development
npm run build     # NSIS installer
```

Verificações do código e organização do projeto: [`docs/building.md`](docs/building.md) e
[`docs/architecture.md`](docs/architecture.md).

## Plataformas

| Sistema | Status |
|---|---|
| Windows 10 / 11, sessões no Windows e no WSL | Suportado |
| Linux | Lista de sessões e notificações devem funcionar, ainda não testado |
| macOS | Ainda não suportado |

## Perguntas frequentes

### O Claudock é gratuito?

Sim. O Claudock é gratuito e de código aberto (AGPL-3.0), sem conta e sem assinatura.

### É uma ferramenta oficial da Anthropic?

Não. O Claudock é um projeto independente, sem vínculo com a Anthropic. Ele só lê arquivos que o
Claude Code grava no seu disco.

### Ele vê o que eu digito ou o que o Claude escreve?

Ele lê o final da transcrição local de cada sessão para mostrar o título e uma prévia da última
resposta do Claude, só no seu computador. Nada disso sai do seu PC.

### Quais terminais ele consegue trazer para a frente?

Windows Terminal, incluindo a aba. Para sessões em outros terminais ou no terminal integrado do
VS Code, o Claudock traz a janela correspondente para a frente.

### Meus dados são coletados?

Só um pequeno ping de uso, que você pode desligar. Ele só me ajuda a saber se o app é realmente
usado. Duas vezes por dia, o Claudock envia a versão do app, o idioma da interface e um id
aleatório gerado na instalação. Nada sobre suas sessões, seu código ou sua conta, e nenhum
endereço IP é armazenado. Para desligar: Configurações > Sistema > Enviar estatísticas de uso.

## Contribuindo

Issues e pull requests são bem-vindos. Comece por [`docs/architecture.md`](docs/architecture.md)
para ter um mapa do código.

## Apoiar

O Claudock é gratuito e de código aberto. Se ele te poupa tempo, você pode apoiar o
desenvolvimento no [PayPal](https://paypal.me/MathisEma), ou simplesmente dar uma estrela ao
repositório. Obrigado!

## Agradecimentos

[Tauri](https://tauri.app) · [Claude Code](https://docs.claude.com/en/docs/claude-code)

## Licença

O Claudock é licenciado sob a [GNU AGPL-3.0](LICENSE). Você pode usar, modificar e compartilhar.
Qualquer versão modificada que você distribuir, ou executar como serviço de rede, deve ser
publicada sob a mesma licença junto com o código-fonte.

O nome e o logo do Claudock não são cobertos por esta licença. Claude é uma marca registrada da
Anthropic.
