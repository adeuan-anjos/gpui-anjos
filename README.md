# gpui-variable-fonts

GPUI modificado usado pelo coss-gpui e pelo Zapzap. Decisão de 28/11/2026: as
correções ficam **só aqui**, sem PR para o Zed. Quando o GPUI atualizar, a
versão nova entra como base e as nossas correções são reaplicadas por cima.

## Como o histórico está organizado

- Branch `upstream`: só cópias exatas dos pacotes publicados no crates.io
  (`gpui-pre` e `gpui-pre-windows`), um commit por versão, sem nenhuma mudança.
- Branch `main`: `upstream` + as nossas correções, uma por commit:
  1. **Fontes variáveis** (`FontVariations` em `Font`/`TextStyle`, instância
     como no CSS, instâncias do layout mantidas no `DrawGlyphRun`).
  2. **DirectWrite**: `opsz` automático em pixels (não pontos) e `kern` ligado
     por padrão (o GPUI o desligava ao montar a `IDWriteTypography`).
  3. **Texto**: largura sem arredondar para pixel lógico (o Taffy já arredonda
     para pixel físico).

Os projetos usam este repositório com `[patch.crates-io]` (veja o README do
coss-gpui, seção "GPUI modificado").

## Atualizar para uma versão nova do GPUI

Quando o GPUI Kit passar a exigir outra versão do `gpui-pre` (por exemplo
`=0.3.15`):

1. No coss-gpui, suba a versão do `gpui-kit` e rode `cargo fetch`; o Cargo vai
   reclamar do patch até o passo 3, o que é esperado. Os pacotes novos ficam em
   `~/.cargo/registry/src/*/gpui-pre-<versão>` e `gpui-pre-windows-<versão>`.
2. Na branch `upstream`, troque as duas pastas pelas cópias novas (apague o
   conteúdo antigo, copie o novo, remova `.cargo_vcs_info.json` e `.cargo-ok`)
   e faça um commit `Base: gpui-pre e gpui-pre-windows <versão>`.
3. Na `main`, `git rebase upstream`. Se um commit nosso não encaixar, o Git
   para no conflito: resolva mantendo a intenção descrita acima.
4. Confira no coss-gpui:
   - `cargo clippy --workspace -- -D warnings` e `cargo test -p coss-gpui --lib`;
   - `COSS_DOCS_MEASURE=1` na documentação: cada rótulo do Button deve ficar a
     no máximo ~0,3 px do Chrome (a diferença restante vem de DirectWrite ×
     HarfBuzz em alguns pares de kerning);
   - `tools/parity/shot.ps1` + `measure.ps1 span`: larguras dos botões iguais
     às do Chrome em pixel físico (140/112/132/148/168 a 200%).
5. Se o GPUI oficial passar a resolver algum dos pontos acima, apague o nosso
   commit correspondente no rebase.

Testes internos do `gpui-pre` não rodam a partir do pacote publicado (faltam
dependências de teste do repositório do Zed); a cobertura do comportamento
fica nos testes e medições do coss-gpui.
