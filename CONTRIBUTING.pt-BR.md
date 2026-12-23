# Como contribuir com o truekeys

[English](CONTRIBUTING.md) · **Português (Brasil)**

Provavelmente ainda faltam alguns ajustes, e qualquer pessoa pode ajudar: correções, testes no jogo,
traduções e documentação. Se este guia e a [versão em inglês](CONTRIBUTING.md) divergirem, vale a em inglês.

Pode usar uma ferramenta de IA. Mostre a ela o [AGENTS.md](AGENTS.md) e confira o resultado: quem
responde pela mudança é você.

## Regra 1: só teclado e mouse nativos, nunca um controle simulado

- Uma tecla envia as ações do próprio jogo ou age como uma das teclas `[native]`. Ela nunca aperta um
  botão, move um analógico ou puxa um gatilho, nem como solução provisória.
- Nada de novos alvos `pad:` no `config/truekeys.ini`.
- Nada de código que escreva o estado do controle do jogo, imite um controle ou deixe passar o do host
  enquanto o teclado e o mouse estão em uso.
- Se o jogo só reage a um botão do controle, intercepte essa checagem para que ela leia a ação do jogo.
  Se não achar um caminho nativo, descreva o que encontrou em vez de enviar um contorno pelo controle.

Inclinar a moto e a bicicleta (`Num8` / `Num5`) ainda usa o analógico. É uma falha conhecida, não um
exemplo a seguir.

## Regra 2: uma função, uma tecla

- Em cada situação (a pé, mirando, no carro, no menu), uma função tem **uma** tecla. Para mudá-la de
  lugar, tire-a da tecla antiga na mesma mudança.
- Uma tecla pode ter várias ações quando são a mesma função em contextos diferentes, e pode fazer coisas
  diferentes em situações diferentes.
- **Exceção:** `[menu]` e `[map]` mantêm os atalhos comuns de PC (Esc, Backspace e botão direito voltam;
  Enter, Espaço e botão esquerdo confirmam; a rodinha sobe e desce).

Essas regras valem para o padrão e para o código. No seu próprio `truekeys.ini`, use as teclas que quiser.

## Antes de abrir um pull request

- **Teste no jogo**, na [versão compatível](README.pt-BR.md#versão-compatível), mais de uma vez. Diga qual
  host usou e em quais situações testou. Se não conseguiu testar, diga isso também.
- **Não mude linhas `[native]` com o jogo aberto**, porque ele pode fechar com erro.
- **Rode os testes** (os comandos estão em [Build](README.md#build)).
- **Se mudou o `config/truekeys.ini`:** depois do commit, rode `tools/previous_defaults.py`, faça commit
  de `config/previous/` e liste no pull request os controles que mudou.
- **Não envie nada do jogo**: nem executável, nem arquivos, nem código descompilado.
- **Não deixe teclas fixas no código**: elas vêm do `truekeys.ini`, para funcionar em outros teclados.
- Mantenha a organização das pastas e faça uma mudança por pull request.
- O que você enviar fica sob a licença do projeto, a [GNU GPL v3.0](LICENSE).

## Como achar a ação certa

- `data/actions.tsv` é a tabela de ações do jogo.
- No jogo, **F11** grava os controles por contexto, e **F8** grava quais ações cada tecla acionou.
- O `truekeys-run<N>.log`, ao lado do jogo, lista as teclas lidas e cada tecla apertada.
