# gpui-anjos

GPUI com as nossas correções, usado pelo coss-gpui e pelo Zapzap. Decisão de
28/11/2026: as correções ficam **só aqui**, sem PR para o Zed. Quando o GPUI
atualizar, a versão nova entra como base e as nossas correções são reaplicadas
por cima. Toda correção futura no GPUI também entra aqui.

## Como os projetos usam

Não há cópia fixa no computador: o Cargo baixa este repositório sozinho
(cache em `~/.cargo/git`). No `Cargo.toml` do projeto que está sendo
compilado:

```toml
[patch.crates-io]
gpui-pre = { git = "https://github.com/adeuan-anjos/gpui-anjos", branch = "main" }
gpui-pre-windows = { git = "https://github.com/adeuan-anjos/gpui-anjos", branch = "main" }
```

O commit usado fica gravado no `Cargo.lock`. Depois de enviar uma correção
nova, atualize os projetos com `cargo update -p gpui-pre -p gpui-pre-windows`.
Como o repositório é privado, o Cargo baixa com o `git` do sistema
(`net.git-fetch-with-cli = true` no `.cargo/config.toml` dos projetos).

## Como o histórico está organizado

- Branch `upstream`: só cópias exatas dos pacotes publicados no crates.io
  (`gpui-pre` e `gpui-pre-windows`), um commit por versão, sem mudanças.
- Branch `main`: `upstream` + as nossas correções, uma por commit:
  1. **Fontes variáveis** (`FontVariations` em `Font`/`TextStyle`, instância
     como no CSS, instâncias do layout mantidas no `DrawGlyphRun`).
  2. **DirectWrite**: `opsz` automático em pixels (não pontos) e `kern` ligado
     por padrão (o GPUI o desligava ao montar a `IDWriteTypography`).
  3. **Texto**: largura sem arredondar para pixel lógico (o Taffy já arredonda
     para pixel físico).

## Fazer uma correção nova

1. Clone numa pasta temporária: `git clone https://github.com/adeuan-anjos/gpui-anjos`.
2. Durante o trabalho, aponte o `[patch]` do projeto para a pasta clonada com
   `path = "..."` para compilar sem enviar nada.
3. Um commit por correção na `main`, explicando o problema e como foi medido;
   acrescente a correção à lista acima.
4. `git push`, volte o `[patch]` para `git = ...`, rode
   `cargo update -p gpui-pre -p gpui-pre-windows` no projeto e apague o clone.

## Atualizar para uma versão nova do GPUI

Quando o GPUI Kit passar a exigir outra versão do `gpui-pre` (por exemplo
`=0.3.15`):

1. Clone este repositório numa pasta temporária.
2. No coss-gpui, suba a versão do `gpui-kit` e rode `cargo fetch` (o patch vai
   reclamar até o passo 4, o que é esperado). Os pacotes novos ficam em
   `~/.cargo/registry/src/*/gpui-pre-<versão>` e `gpui-pre-windows-<versão>`.
3. Na branch `upstream`, troque as duas pastas pelas cópias novas (apague o
   conteúdo antigo, copie o novo, remova `.cargo_vcs_info.json` e `.cargo-ok`)
   e faça um commit `Base: gpui-pre e gpui-pre-windows <versão>`.
4. Na `main`, `git rebase upstream`. Se um commit nosso não encaixar, o Git
   para no conflito: resolva mantendo a intenção descrita acima. Envie as duas
   branches (`git push --force-with-lease origin main upstream`).
5. Confira no coss-gpui:
   - `cargo clippy --workspace -- -D warnings` e `cargo test -p coss-gpui --lib`;
   - `COSS_DOCS_MEASURE=1` na documentação: cada rótulo do Button deve ficar a
     no máximo ~0,3 px do Chrome (a diferença restante vem de DirectWrite ×
     HarfBuzz em alguns pares de kerning);
   - `tools/parity/shot.ps1` + `measure.ps1 span`: larguras dos botões iguais
     às do Chrome em pixel físico (140/112/132/148/168 a 200%).
6. Se o GPUI oficial passar a resolver algum dos pontos acima, descarte o nosso
   commit correspondente no rebase.

Testes internos do `gpui-pre` não rodam a partir do pacote publicado (faltam
dependências de teste do repositório do Zed); a cobertura do comportamento
fica nos testes e medições do coss-gpui.

## Licença

Apache-2.0, como o GPUI (veja `gpui-pre/LICENSE-APACHE`).
