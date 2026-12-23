<p align="center">
  <img src="docs/img/truekeys-banner.svg" alt="truekeys" width="560">
</p>

<p align="center"><a href="README.md">English</a> · <b>Português (Brasil)</b></p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/img/banner-dark.gif">
    <img alt="As teclas mudando conforme a situação do jogador" src="docs/img/banner-light.gif" width="100%">
  </picture>
</p>

<p align="center">
  <a href="https://fivenine.github.io/truekeys/"><img src="docs/img/open-map.svg" alt="Abrir o mapa interativo das teclas" height="56"></a>
</p>

Controles nativos de teclado e mouse para uma versão de console de um jogo que roda no PC por meio de hosts.

> **Este é um fork da comunidade** do [FiveNine/truekeys](https://github.com/FiveNine/truekeys),
> mantido por [mbeltrao01](https://github.com/mbeltrao01). O truekeys foi criado por **FiveNine** e
> seus contribuidores; este fork continua esse trabalho. Veja os [Créditos](#créditos) e
> [o que há de diferente](#o-que-há-de-diferente-neste-fork).

> **Ainda em andamento.** Provavelmente ainda faltam alguns ajustes: parte das mudanças só passou por
> testes automáticos, não pelo jogo. Todo mundo é livre para contribuir com correções, testes ou
> traduções. Veja [Como contribuir](#como-contribuir).

Esta página traz tudo o que você precisa para instalar e usar. Os detalhes técnicos e a lista
completa de mudanças de cada versão estão no [README em inglês](README.md).

## O que há de diferente neste fork

Ele parte do truekeys 0.6.2. "Não testado no jogo" quer dizer que só os testes automáticos cobrem a mudança.

- **0.10.6**: o mouse mexe a visão enquanto você analisa um personagem (botão direito + C), como o analógico
  direito do controle. Confirmado no jogo. Com `camera = native`, ela agora gira pelo próprio movimento do
  mouse, como na mira, e não na velocidade de um analógico. Confirmado no jogo.
  A rodinha do mouse dá zoom na câmera do celular, em vez de trocar de arma. Confirmado no jogo.
  A luz da câmera do celular fica no botão do meio do mouse, e não no `Tab`, que ali também sacava a arma;
  as teclas estão na nova seção `[phone_camera]`. Confirmado no jogo. Os avisos na tela mostram essas teclas:
  o botão do meio para a luz e a rodinha para o zoom. Não testado no jogo.
- **0.10.5**: nas [teclas do mbeltrao01](#teclas-do-mbeltrao01), o R a pé voltou a bater como antes da
  0.9, para arrombar portas nos roubos. Testado no jogo: funciona.
- **0.10.4**: uma predefinição nova com as [teclas do mbeltrao01](#teclas-do-mbeltrao01).
- **0.10.3** (não testada no jogo): descer com o drone não sai mais dele, quem sai é o `F`. O mouse
  vira o drone cerca de três vezes mais rápido (`drone_sensitivity`). Na predefinição com tudo perto
  do WASD, Tab + X larga a arma.
- **0.10.2**: modo foto dentro do carro com as mesmas teclas de quando se está a pé; drone da missão
  com o mouse, W A S D, Espaço e Ctrl; rodinha e botões do mouse em todas as abas do menu de pausa;
  Q confirma o personagem dentro de um veículo.
- **0.10.1**: os avisos de botão mostram quando segurar a tecla e quando apertar duas vezes.
- **0.10.0**: o aplicativo foi refeito para ninguém precisar conhecer o `truekeys.ini`, e está todo
  em português também.
- **0.9**: apertar duas vezes (`double:`), mais teclas internas, a predefinição "Perto do WASD (RDR2 /
  GTA 5)" e a mosca controlada pelo mouse.
- **0.8**: o mouse também funciona como o analógico direito em lojas, inspeções e minijogos, além de
  várias correções tiradas das issues do projeto original.
- **0.7**: reúne os pull requests que estavam esperando no projeto original.

## Instalação

1. Baixe em [Releases](https://github.com/mbeltrao01/truekeys/releases):
   - **Windows:** `truekeys-<versão>-windows.zip`. **Extraia tudo** para uma pasta (botão direito →
     *Extrair Tudo…*): o `truekeys.exe` precisa do `truekeys.dll` ao lado dele.
   - **Linux:** `truekeys` (um arquivo só; antes, torne-o executável com `chmod +x truekeys`).
2. Abra o `truekeys`. Na aba **Início**, escolha a pasta do jogo (a que tem o `.exe`). O aplicativo
   confere se o jogo é a [versão compatível](#versão-compatível).
3. Clique em **Instalar**.
4. Abra o jogo pelo seu host, como sempre. Para jogar sem o truekeys, desinstale-o.

**Para atualizar**, abra a versão nova e clique em **Atualizar**. Seu `truekeys.ini` recebe as teclas
padrão novas e mantém tudo o que você mudou; o arquivo antigo fica como `truekeys.ini.before-<n>`.

**Desinstalar** devolve os arquivos do jogo como estavam e apaga tudo o que o truekeys criou, inclusive
o `truekeys.ini` e as cópias dele. Se quiser guardar suas teclas, copie esse arquivo antes.

O que ele coloca na pasta do jogo:

- `amd_fidelityfx_loader_xbox.dll`: o truekeys entra no lugar do carregador do FidelityFX. O original
  fica guardado como `amd_fidelityfx_loader_xbox_original.dll` e continua sendo usado.
- `input_icons_truekeys.gfx`: os ícones das teclas nos avisos de botão.
- `truekeys.ini`: as suas teclas.

Sem janela: `truekeys --install <pasta do jogo>` (também `--uninstall` e `--status`).

### Mudar as teclas

Na aba **Controles**, escolha uma situação à esquerda (a pé, em um veículo, nos menus) e clique em uma
tecla para ver tudo o que ela faz. Você pode adicionar uma função ao apertar, tocar, segurar ou tocar
duas vezes, passar uma função para outra tecla ou arrastar uma tecla sobre outra para trocar as duas.

Ao salvar, o aplicativo guarda antes uma cópia do arquivo antigo. Com o jogo aberto, as mudanças valem
em cerca de um segundo, menos as das teclas `[native]`, que esperam o jogo fechar.

Em **Predefinições** há conjuntos prontos de teclas, que também podem ser trocados por um atalho durante
o jogo. As **Configurações** têm as opções de mouse e de tempo, as cópias de segurança, o registro e o idioma.

### Teclas do mbeltrao01

As teclas do jogador que mantém este fork, prontas para usar. No aplicativo: **Predefinições** →
**Teclas do mbeltrao01** → **Usar**. As suas velocidades do mouse, os tempos e a opção do VODKA ficam
como estão, e você pode voltar para outra predefinição quando quiser. O arquivo também está
[separado](https://github.com/mbeltrao01/truekeys/releases/latest/download/mbeltrao01.truekeys.ini), para trazer com **Importar…** ou editar.

| Tecla | O que faz |
|---|---|
| `R` | Bater, a pé e em veículo |
| `T` | Recarregar |
| `L Ctrl` | Tocar: agachar. Segurar: descansar |
| `L Alt` | Segurar: menu de personagens, `Q` confirma |
| `X` | Guardar a arma; na roda de armas (`Tab` segurado), largar a arma |
| `B` | Marcar. Segurar: a segunda opção |
| `V` | Câmera. Mirando: mira da arma; segurar: luneta / função especial da arma |
| `Mouse 3 / 4 / 5` | Telefone / pausa / mapa |
| `Wheel` | A pé: armas. Em veículo: estação do rádio |
| `E` | Interagir. Em veículo, segurar: conversar, com o clique esquerdo / direito respondendo |
| `H` | Em veículo, segurar: o teto |
| `1 / 3` | Em veículo: setas |
| `L Shift / L Ctrl` | Moto e bicicleta: inclinar |
| `Mouse` | Pilota aviões e helicópteros; segure `L Ctrl` para olhar em volta |

Precisa de um mouse com dois botões laterais. O medidor de pressão não tem tecla aqui: para a academia, a
furadeira do cofre ou andar devagar com o carro, escolha uma nas **Configurações**.

### PengVIn

O [PengVIn](https://github.com/lobomfz/PengVIn) roda o jogo no Linux sem Wine. Marque a opção do PengVIn
no instalador do Linux, ou use `--install <pasta do jogo> --pengvin`. Isso acrescenta uma segunda cópia
do truekeys (`vcruntime140_1.dll`) e desliga o modo de teclado do próprio PengVIn no `config.toml`,
porque os dois não funcionam juntos. Desinstalar desfaz as duas coisas.

### VODKA

O [VODKA](https://github.com/skuza-oss/vodka) tem um modo próprio de teclado e mouse, que briga com o
truekeys. Marque a opção do VODKA no instalador, ou use `--install <pasta do jogo> --vodka`, para
desligar esse modo. Suas teclas ficam no `truekeys.ini`: não aponte o arquivo de teclas do VODKA para
ele, porque os dois formatos são diferentes. Desinstalar desfaz a mudança.

### Avisos do antivírus

O instalador não tem assinatura digital, e um plug-in que fica no lugar de uma DLL do jogo e lê o
teclado parece malware para alguns antivírus. Cada versão publicada traz o SHA-256 dos arquivos para
você conferir, e tudo é compilado a partir do código deste repositório.

## O que é

Cada tecla envia as **ações do próprio jogo** para a situação em que você está, em vez de fingir ser um
controle. O mouse vira a câmera dentro do próprio jogo e funciona nos menus, no mapa, na roda de armas
e nos minijogos, e os avisos mostram teclas em vez de botões de controle.

Nada do jogo vem incluído e o executável dele não é alterado: o truekeys é instalado ao lado da **sua
própria cópia**.

## Versão compatível

| Arquivo | SHA-256 |
|---|---|
| `game.exe` | `e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993` |

O instalador recusa qualquer outra. Você também precisa de um host que rode o jogo no PC, carregue as
DLLs que vêm com ele e entregue a entrada direta do mouse (`WM_INPUT`), ou do [PengVIn](#pengvin).

## Como usar

- **Teclas:** ficam no `truekeys.ini`, ao lado do jogo. O próprio arquivo explica o formato (em inglês).
- **Controle:** com `host_pad = auto` (o padrão), aperte um botão do controle e o jogo passa para ele;
  mexa no teclado ou no mouse e o jogo volta para você. É um aparelho por vez.
- **Mouse:** `sensitivity` é a velocidade geral, com ajustes separados para mirar, dirigir, voar e
  pilotar o drone. Se o mouse não funcionar em alguma loja ou minijogo, aperte **U**
  (`right_stick_key`); apertar de novo devolve o mouse à câmera.
- **Armas:** 1 a 6 escolhem o tipo de arma, e a rodinha passa de uma para outra.
- **Pressão do gatilho:** toque em **Alt** e mova o mouse para cima ou para baixo para ajustar de 0 a
  100% (academia, furadeira do cofre, acelerar aos poucos). Se o carro andar muito devagar, aumente.
- **Aeronaves:** W / S são o acelerador. `plane_steer` e `heli_steer` colocam o avião e o helicóptero
  no mouse.
- **Pesca:** rodinha para baixo recolhe a linha e para cima solta; A / D conduzem o peixe.
- **Janela de outro mod:** defina `overlay_key` e aperte essa tecla para soltar o mouse.
- **Registro:** ligue em **Configurações** (ou `log = on`). Os arquivos `truekeys.log` e
  `truekeys-run<N>.log` ficam na pasta do jogo.

As predefinições mudam várias dessas teclas. A aba **Controles** sempre mostra as suas.

### Teclas padrão

Todas também estão no [mapa interativo do projeto original](https://fivenine.github.io/truekeys/). As imagens estão em inglês.

<details>
<summary><b>A pé</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/foot-dark.png">
  <img alt="A pé: teclas e mouse" src="docs/img/foot-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Mirando (botão direito segurado)</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/aim-dark.png">
  <img alt="Mirando (botão direito segurado): teclas e mouse" src="docs/img/aim-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Roda de armas (Tab segurado)</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/wheel-dark.png">
  <img alt="Roda de armas (Tab segurado): teclas e mouse" src="docs/img/wheel-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Carro e moto</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/car-dark.png">
  <img alt="Carro e moto: teclas e mouse" src="docs/img/car-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Menu do rádio</b> (Q no carro)</summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/radio-dark.png">
  <img alt="Menu do rádio (Q no carro): teclas e mouse" src="docs/img/radio-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Bicicleta</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/bicycle-dark.png">
  <img alt="Bicicleta: teclas e mouse" src="docs/img/bicycle-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Barco</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/boat-dark.png">
  <img alt="Barco: teclas e mouse" src="docs/img/boat-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Helicóptero e avião</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/air-dark.png">
  <img alt="Helicóptero e avião: teclas e mouse" src="docs/img/air-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Paraquedas</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/parachute-dark.png">
  <img alt="Paraquedas: teclas e mouse" src="docs/img/parachute-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Minijogos de abrir fechaduras</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/lockpick-dark.png">
  <img alt="Minijogos de abrir fechaduras: teclas e mouse" src="docs/img/lockpick-light.png" width="100%">
</picture>
</p>
</details>

<details>
<summary><b>Menus e mapa</b></summary>
<p>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/img/menu-dark.png">
  <img alt="Menus e mapa: teclas e mouse" src="docs/img/menu-light.png" width="100%">
</picture>
</p>
</details>

## Problemas comuns

Antes de pedir ajuda, ligue o registro, jogue até o problema acontecer e envie o `truekeys.log` e o
`truekeys-run<N>.log` mais novo.

- **Instalei e nada mudou:** confira se o instalador diz que está instalado e atualizado na pasta de
  onde o host abre o jogo. Verificar ou atualizar os arquivos do jogo desfaz a instalação; instale de novo.
- **Uma tecla faz duas coisas:** use `host_pad = auto`.
- **O controle não funciona:** use `host_pad = auto`, e não `ignore` nem `keep`.
- **O mouse não vira a câmera:** use o modo de teclado e mouse do host e clique uma vez na janela do jogo.
- **A câmera do carro volta sozinha:** use `vehicle_auto_center = off`.
- **Os avisos mostram botões de controle:** desligue a troca de ícones do host e confira se
  `input_icons_truekeys.gfx` está ao lado do jogo.
- **"Nenhum executável compatível":** escolha a pasta com o `.exe` e confira a [versão](#versão-compatível).
- **Uma função nova não funciona depois de atualizar:** abra o aplicativo e clique em **Atualizar**.

## Compilar

Os comandos estão em [Build](README.md#build), e o funcionamento interno em
[How it works](README.md#how-it-works) (em inglês).

## Como contribuir

Provavelmente ainda faltam alguns ajustes, e toda ajuda é bem-vinda: corrigir, testar no jogo,
traduzir ou melhorar a documentação. Faça um fork, mude o que quiser e abra um
[pull request](https://github.com/mbeltrao01/truekeys/pulls), em português ou inglês. Achou um
problema? Conte nas [issues](https://github.com/mbeltrao01/truekeys/issues). Antes de mudar algo, leia o
[guia de contribuição](CONTRIBUTING.pt-BR.md), que tem duas regras principais: só teclado e mouse
nativos (nunca simular um controle) e uma tecla por função. Você também é livre para continuar o
projeto no seu próprio fork, dentro da licença.

## Licença

[GNU General Public License v3.0](LICENSE) para tudo, menos o conteúdo de terceiros listado em
[THIRD-PARTY.md](THIRD-PARTY.md). Você pode usar, mudar e compartilhar o truekeys, mas qualquer cópia ou
versão modificada que você distribuir precisa continuar sob a GPL e com o código-fonte disponível.

## Créditos

**O truekeys foi criado por [FiveNine](https://github.com/FiveNine)**, que
escreveu a maior parte do que está aqui. Este fork só continua esse trabalho; o projeto original é [FiveNine/truekeys](https://github.com/FiveNine/truekeys).

**Contribuidores do projeto original**: [MaximusStalsky](https://github.com/MaximusStalsky), [Night6767](https://github.com/Night6767), [r32601366](https://github.com/r32601366), [Mikurosama](https://github.com/Mikurosama), [LightEastDS](https://github.com/LightEastDS), [nastyoof](https://github.com/nastyoof), [rafafunt](https://github.com/rafafunt), [theoutlawvv](https://github.com/theoutlawvv), [drdredd007](https://github.com/drdredd007), [cxy0072019-sketch](https://github.com/cxy0072019-sketch), [FIocker](https://github.com/FIocker) e
[todos os outros de lá](https://github.com/FiveNine/truekeys/graphs/contributors).

**Pull requests trazidos para este fork**, de:

- [BJ-Hawk](https://github.com/BJ-Hawk): jogar ou largar um item não chuta mais a lixeira ([#214](https://github.com/FiveNine/truekeys/pull/214))
- [bencrow7-cpu](https://github.com/bencrow7-cpu): facas e armas brancas ([#204](https://github.com/FiveNine/truekeys/pull/204))
- [cxy0072019-sketch](https://github.com/cxy0072019-sketch): o cortador de grade do capítulo 5 ([#143](https://github.com/FiveNine/truekeys/pull/143))
- [DaSonOfPoseidon](https://github.com/DaSonOfPoseidon): aviões: inclinação e manche no mouse ([#169](https://github.com/FiveNine/truekeys/pull/169))
- [gw1337x](https://github.com/gw1337x): PengVIn: teclado e ponteiro no Wayland ([#202](https://github.com/FiveNine/truekeys/pull/202))
- [hugocosta7400-ops](https://github.com/hugocosta7400-ops): a tradução para o português que deu origem a esta ([#234](https://github.com/FiveNine/truekeys/pull/234))
- [kamotora](https://github.com/kamotora): Company Cars: G confirma ([#231](https://github.com/FiveNine/truekeys/pull/231))
- [lucius-core](https://github.com/lucius-core): PengVIn: as configurações mais novas ([#235](https://github.com/FiveNine/truekeys/pull/235))
- [m0rphMZ](https://github.com/m0rphMZ): teclas de direção nos teclados numéricos do jogo ([#175](https://github.com/FiveNine/truekeys/pull/175))
- [ncla](https://github.com/ncla): o mapa mantém aberto o cartão do lugar escolhido ([#196](https://github.com/FiveNine/truekeys/pull/196))
- [Vausito](https://github.com/Vausito): `overlay_key` ([#240](https://github.com/FiveNine/truekeys/pull/240))
- [voznyiarsen](https://github.com/voznyiarsen): o cabo do Cartel Heist no mouse ([#182](https://github.com/FiveNine/truekeys/pull/182)); o drone da missão no mouse ([#218](https://github.com/FiveNine/truekeys/pull/218))

**O editor de teclas** foi adaptado do editor de truekeys do ClearW0lf, e os desenhos dos botões e
das teclas são baseados no "Input Prompts" de [Kenney](https://www.kenney.nl). Veja o
[THIRD-PARTY.md](THIRD-PARTY.md) sobre eles e as fontes.

**Jogadores cujos relatos no projeto original levaram a mudanças aqui**: [Alecanuto](https://github.com/Alecanuto) (#174), [aleksey-shorikov](https://github.com/aleksey-shorikov) (#154), [andre-proc](https://github.com/andre-proc) (#59, #105), [CharlieR65](https://github.com/CharlieR65) (#168), [Dmgwolf](https://github.com/Dmgwolf) (#248), [DOLPHIN-N1](https://github.com/DOLPHIN-N1) (#194), [gunnakill](https://github.com/gunnakill) (#251), [hbrar0066](https://github.com/hbrar0066) (#211), [hitmark45](https://github.com/hitmark45) (#245), [ISPB1](https://github.com/ISPB1) (#148), [kokhao1-sketch](https://github.com/kokhao1-sketch) (#172), [LoneStarWest-sudo](https://github.com/LoneStarWest-sudo) (#215), [May2Beez](https://github.com/May2Beez) (#97), [mazui-kaz](https://github.com/mazui-kaz) (#190), [PastilKhersi](https://github.com/PastilKhersi) (#253), [PhantomGamers](https://github.com/PhantomGamers) (#92), [Plan-Bi](https://github.com/Plan-Bi) (#171), [PNove0220](https://github.com/PNove0220) (#178), [r32601366](https://github.com/r32601366) (#64), [Roy04431](https://github.com/Roy04431) (#128, #149, #209), [savinienleunis](https://github.com/savinienleunis) (#207), [SEM31337](https://github.com/SEM31337) (#166), [SKAraboss](https://github.com/SKAraboss) (#177), [srcbda](https://github.com/srcbda) (#93), [tachyonFlux](https://github.com/tachyonFlux) (#150), [theendlesswatch](https://github.com/theendlesswatch) (#116), [thefirik-commits](https://github.com/thefirik-commits) (#173), [wHxBoss](https://github.com/wHxBoss) (#233), [Womcataclysm](https://github.com/Womcataclysm) (#197, #198), [xkiragod-glitch](https://github.com/xkiragod-glitch) (#137), [yangchenD2xi](https://github.com/yangchenD2xi) (#186), [zappthed](https://github.com/zappthed) (#151).

**Este fork** é mantido por [mbeltrao01](https://github.com/mbeltrao01), que também testa no jogo.

Os commits do projeto original e dos pull requests incluídos aqui estão no histórico deste
repositório com o nome de quem os fez. A licença não mudou: [GNU GPL v3.0](LICENSE).
