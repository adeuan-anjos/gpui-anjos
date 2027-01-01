# gpui-anjos

> **English:** unofficial fork of [GPUI](https://gpui.rs) (from Zed) and of
> `gpui-base` (from GPUI Kit) with rendering, text, scrolling and Windows fixes.
> Not affiliated with Zed Industries or Longbridge. Docs in Brazilian Portuguese.

GPUI e `gpui-base` (primitivas do GPUI Kit) com as nossas correções, usados
pelo coss-gpui e pelo Zapzap. Decisão de
28/11/2026: as correções ficam **só aqui**, sem PR para o Zed. Quando o GPUI
atualizar, a versão nova entra como base e as nossas correções são reaplicadas
por cima. Toda correção futura no GPUI também entra aqui.

## Como os projetos usam

Não há cópia fixa no computador: o Cargo baixa este repositório sozinho
(cache em `~/.cargo/git`). No `Cargo.toml` do projeto que está sendo
compilado:

```toml
[patch.crates-io]
gpui = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "<commit>" }
gpui_platform_windows = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "<commit>" }
gpui_renderer_d3d11 = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "<commit>" }
gpui-base = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "<commit>" }
# Renderizadores das outras plataformas (Metal no macOS/iOS, WGSL no Linux e na web):
gpui_platform_apple = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "<commit>" }
gpui_renderer_wgpu = { git = "https://github.com/adeuan-anjos/gpui-anjos", rev = "<commit>" }
```

O branch `gpui-0.3` segue o GPUI oficial 0.3.0 e o `gpui-base` 1.2.0. A `main`
fica no `gpui-pre` 0.3.14, para quem ainda usa o coss-gpui até a v0.14.1.
Fixe um commit (`rev`): cada versão do coss-gpui diz qual foi testado.

Sem as duas últimas linhas, um build no macOS ou no Linux usa os shaders
originais do crates.io, sem as correções de renderização (23 e 25). No Windows
elas não entram no grafo: o Cargo só avisa que o patch não foi usado.

O commit usado fica gravado no `Cargo.lock`. Depois de enviar uma correção
nova, atualize os projetos com `cargo update -p gpui-pre -p gpui-pre-windows -p gpui-base`.

## O que mudou na passagem para o GPUI 0.3.0

- **37** (desempenho do 0.3.16) saiu: o oficial a tem.
- **9, 15, 22, 27 e 29** (popups do `gpui-base`) saíram: moram no coss-gpui
  (`src/base_popup.rs`).
- As pastas têm os nomes dos pacotes oficiais, e o renderizador do Windows
  virou um pacote à parte (`gpui_renderer_d3d11`).

As demais, da lista abaixo, continuam.

## Como o histórico está organizado

- Branch `upstream`: só cópias exatas dos pacotes publicados no crates.io
  (`gpui-pre`, `gpui-pre-windows`, `gpui-pre-apple`, `gpui-pre-wgpu` e
  `gpui-base`), um commit por versão, sem mudanças.
- Branch `main`: `upstream` + as nossas correções (uma por commit) e os
  merges de cada versão nova. Correções atuais:
  1. **Fontes variáveis** (`FontVariations` em `Font`/`TextStyle`, instância
     como no CSS, instâncias do layout mantidas no `DrawGlyphRun`).
  2. **DirectWrite**: `opsz` automático em pixels (não pontos) e `kern` ligado
     por padrão (o GPUI o desligava ao montar a `IDWriteTypography`).
  3. **Texto**: largura sem arredondar para pixel lógico (o Taffy já arredonda
     para pixel físico).
  4. **Rolagem aninhada**: a roda do mouse rola só o contêiner mais interno
     que ainda pode andar; no fim dele, o evento segue para os de fora, como
     no navegador. Antes, todos os contêineres sob o ponteiro rolavam juntos.
  5. **`gpui-base`, campos de texto**: altura do cursor configurável
     (`set_caret_height`; o navegador usa a altura da fonte, não a da linha);
     `set_dim_when_disabled(false)` para não esmaecer o texto duas vezes
     quando o campo inteiro já fica translúcido; campo desabilitado sai da
     ordem do Tab.
  6. **Rolagem aninhada sem engolir o evento**: o contêiner que andou marca o
     evento como consumido (`Window::scroll_consumed`) em vez de parar a
     propagação, então os `on_scroll` do próprio elemento e dos de fora
     continuam rodando; `List` também respeita a marca.
  7. **Anéis como no CSS**: sombra com `spread` e sem desfoque nem
     deslocamento vira borda oca, com o raio crescido pelo `spread`
     (css-backgrounds-3). Antes, o anel ficava com o raio do elemento e
     pintava por dentro de fundos translúcidos.
  8. **`img`, espera do substituto**: `StyledImage::loading_delay` (padrão 200
     ms; zero mostra o `with_loading` desde o primeiro quadro).
  9. **`gpui-base`, margem dos popups**: `Popup::margin`/`Popover::margin`
     (padrão 8 px) para usar o `collisionPadding` de 5 px do Base UI.
  10. **Rolagem suave da roda** (`smooth_wheel_scroll()`, opcional por
      contêiner): porte da `ScrollOffsetAnimationCurve` do Chromium. Cada
      clique anda 100/3 px por linha (100 px com as 3 linhas do Windows, como
      no Chrome) numa curva ease-in-out de 100–200 ms conforme a distância;
      cliques no meio da animação continuam dela, mantendo a velocidade.
      Touchpad (deltas precisos) continua imediato. Antes, cada clique
      saltava 3 × altura da linha (~78 px) num único quadro. Vale também para
      `List::smooth_wheel_scroll()` (a animação anda em passos relativos, então
      itens medidos no meio dela não a atrapalham). Para teclado,
      `ScrollHandle::animate_offset_to(destino, ScrollAnimationKind::Keyboard, cx)`
      usa a mesma curva com 150 ms fixos (`kConstant` do Chromium), e
      `ScrollHandle::target_offset()` dá o destino da animação em curso, para
      teclas seguidas somarem; `set_offset` cancela a animação.
  11. **`uniform_list`**: monta também a linha que passa por baixo do espaço
      interno de baixo (antes a faixa ficava vazia e a linha surgia de
      repente); usa o espaço interno arredondado ao pixel, como o
      `Interactivity`, para o fim da rolagem bater com o `max_offset`; mede o
      primeiro item no layout só no tamanho `Infer`; e um item de altura zero
      não faz montar a lista inteira a cada quadro.
  12. **Altura de linha do texto**: sem arredondar ao pixel do dispositivo
      (21,7 px ficava 21,5 px a 200% e um texto de dez linhas terminava 2 px
      acima do Chrome). Só o glifo cai num pixel inteiro, no `paint_glyph`.
  13. **Quebra de linha**: o espaço depois da última palavra não conta para a
      largura, como no CSS; antes, uma palavra que cabia por menos que a
      largura do espaço descia para a linha seguinte.
  14. **`svg` sem cor**: usa a cor do texto em volta (`currentColor` do
      navegador). Antes não pintava nada; os ícones precisavam da cor
      explícita e um ícone dentro de um botão não seguia a cor do botão.
  15. **`gpui-base`, `anchor` do Base UI**: `PopupReference` posiciona um
      `Popup`/`Popover` contra a caixa de outro elemento (o seletor de reação e
      o menu da barra de ações do chat abrem contra a barra inteira).
  16. **Altura medida sem arredondar**: a altura de um elemento medido (texto)
      fica exata; só a largura arredonda para cima. Antes, cada texto ganhava
      uma fração (43,4 → 43,5 px) e uma conversa somava até 1 px a mais que o
      Chrome.
  17. **`text-wrap: balance`**: `TextStyle::text_balance` / `Styled::text_balance`
      (o `text-balance` do Tailwind), linhas de tamanho parecido em textos de
      até seis linhas.
  18. **Largura medida sem arredondar**: a largura de um texto também fica
      exata, como no navegador; a quebra de linha ganha a folga de 1 pixel do
      dispositivo que o arredondamento dava. Antes, cada texto ganhava uma
      fração, e uma fila de textos alinhada ao fim ou centralizada (a dica do
      compositor, uma lista de abas) andava até 1 px.
  19. **Alinhamento sem o espaço do fim da linha**: numa linha quebrada, os
      espaços antes da quebra não contam para centralizar ou alinhar à direita
      (ficam pendurados, como no CSS). Antes, uma linha centrada que terminava
      num espaço ficava meio espaço à esquerda.
  20. **Janelas de ferramentas sem tela**: `GPUI_WINDOWS_CLOAKED` cria a janela
      camuflada pelo DWM (sem aparecer, sem barra de tarefas, sem foco), e o
      recurso `render-to-image` libera `Window::render_to_image` fora dos
      testes, para a janela gravar as próprias capturas.
  21. **Foco por ponto para ferramentas visuais**: com `render-to-image`,
      `Window::focus_at(ponto)` foca o elemento focável de cima naquele ponto
      sem clicar (o foco do teclado chegando nele), para comparar estados de
      foco sem disparar o que abre ao apertar o mouse.
  22. **`gpui-base`, Popover abre no clique**: o gatilho alterna no clique
      (apertar e soltar sobre ele), como o `Popover.Trigger` do Base UI, e não
      ao apertar o botão; o de botão direito continua no apertar.
  23. **Desfoque de sombra como no CSS**: o `blur_radius` de uma `BoxShadow`
      é o raio de desfoque do CSS, e a gaussiana tem desvio padrão de metade
      dele (CSS Backgrounds 3). Os shaders recebiam o raio como desvio padrão:
      toda sombra com desfoque saía duas vezes mais espalhada que no
      navegador (a `shadow-xs` de um botão, 2 px, ia até 6 px do lado).
  24. **Emojis coloridos COLRv1**: no Windows 11, um emoji com árvore de pintura
      COLRv1 (a Segoe UI Emoji tem; degradês, o visual "3D" do Chrome) é
      desenhado pelo Direct2D (`ID2D1DeviceContext7::DrawPaintGlyphRun`, alvo
      WIC em software) em vez das camadas planas do COLRv0. Sem essa interface
      (Windows 10) ou sem COM na thread, fica o caminho COLRv0 de antes.
      Medido no seletor de reação do chat do coss: os emojis 👍 ❤️ deixaram de
      acusar diferença contra o Chrome nos temas escuro e claro.
  25. **Sombra externa recortada fora da caixa**: como no CSS, uma `box-shadow`
      sem `inset` só pinta fora da caixa do elemento (border box com os
      cantos arredondados). O primitivo `Shadow` ganhou `element_bounds` (a
      caixa, arredondada ao pixel como o fundo) e `corner_radii` passou a ser o
      raio dela nos dois tipos de sombra; os shaders HLSL, Metal e WGSL recortam
      a sombra externa para fora e a interna para dentro, com a mesma borda
      suavizada do fundo. Antes, a forma inteira da sombra ficava por baixo do
      elemento e aparecia através de fundos translúcidos: no hover do botão
      padrão do coss (`hover:bg-primary/90` sobre `shadow-primary/24`) o fundo
      saía 228 em vez de 223 no tema escuro e 55 em vez de 60 no claro. O anel
      sem desfoque (correção 7) e a sombra `inset` continuam como estavam. Os
      pacotes `gpui-pre-apple` (Metal) e `gpui-pre-wgpu` (WGSL) entraram no
      fork para receber a mesma lógica.
  26. **`backdrop-filter: blur()`**: `Styled::backdrop_blur(px)` /
      `Style::backdrop_blur` (o `backdrop-blur-*` do Tailwind) e
      `Window::paint_backdrop_blur`. O que já foi desenhado embaixo do
      elemento é desfocado com uma gaussiana de desvio padrão igual ao valor
      do `blur()`, espelhada nas bordas do elemento (como no Chrome), e
      desenhado de volta recortado pela caixa arredondada dele, antes do fundo
      do próprio elemento; a opacidade do elemento mistura o desfoque com o
      fundo nítido. Na cena, é a primitiva `BackdropBlur` (fora de
      `Scene::batches`, para não quebrar os renderers publicados); o renderer
      que a implementa percorre `Scene::batches_with_backdrop_blurs`, com cada
      desfoque depois de tudo o que ele cobre e antes do que é pintado por
      cima. **Só o DirectX (Windows) desenha**: copia a região da tela,
      desfoca em duas passadas (horizontal e vertical; acima de 32 px físicos
      de desvio, numa cópia reduzida, como o Skia) e desenha recortado; os
      quads opacos são desenhados em trechos para o desfoque não ver os que
      ficam por cima dele. As texturas existem só enquanto houver desfoque na
      cena e só do tamanho da área dele. **Nas outras plataformas** (Metal,
      wgpu, web), que vêm do crates.io, o desfoque é ignorado e o elemento é
      desenhado sobre o fundo nítido, como antes.
  27. **`gpui-base`, gatilho fecha o Popover aberto**: apertar o gatilho com o
      popover aberto o fecha (aperto fora do conteúdo) e o clique desse mesmo
      aperto não o abre de novo. Antes, o quadro desenhado entre apertar e
      soltar dava ao gatilho `open == false`, e o popover reabria.
  28. **`ListState::item_top(ix)`**: a distância do começo da lista até o
      alto da linha `ix`, pela soma das alturas já medidas (leitura pura, sem
      mexer na rolagem). O `bounds_for_item` só responde para linhas a partir
      da primeira visível; as de cima, medidas na margem de 1000 px, ficavam
      sem posição. O coss-gpui usa para animar a rolagem até a mensagem
      citada (`ChatHistory::jump_to`), que quase sempre está acima da tela.
  29. **`gpui-base`, `Popup::pass_scroll` / `Positioner::occlude_except_scroll`**:
      o popup continua tapando hover e cliques do que cobre, mas deixa a roda
      do mouse passar (`HitboxBehavior::BlockMouseExceptScroll`). Usado pela
      dica (Tooltip) do coss-gpui: rolando a conversa com o touchpad, uma
      dica que abria embaixo do ponteiro parava a rolagem até o ponteiro se
      mexer (medido com o roteiro de roda do coss-gpui: 200 px e depois
      nada; com a correção, 200, 400, 600, 800).
  30. **`ListState::measure_unmeasured` e `unmeasured_count`**: mede, no
      próximo layout, uma vez, toda linha ainda sem medida (o `measure_all`
      fica ligado para sempre e mede tudo de novo a cada mudança de largura).
      Durante um arrasto da barra, a altura congelada passa a ser a medida.
      O coss-gpui chama com o ponteiro na lista, antes de a pessoa pegar o
      polegar: uma linha acima da tela medida no meio do arrasto mudava a
      posição debaixo do ponteiro e o polegar fugia dele (medido com o passo
      `drag-thumb` do coss-gpui: até 143 px longe do ponteiro; com a
      correção, 0).
  31. **`ListState::measure_unmeasured_some(n)`**: mede, no próximo layout,
      até `n` linhas ainda sem medida, das mais perto da tela para fora,
      sem mexer no que está na tela. Chamada um pouco a cada quadro, mede a
      lista inteira sem um quadro longo. O coss-gpui usa (8 por quadro)
      logo depois de cada página entrar: a barra de rolagem chega sozinha ao
      tamanho final, e passar o ponteiro nela não a muda mais (medir tudo de
      uma vez ao passar o ponteiro, a correção 30, encolhia o polegar na hora,
      de 156 para 37 px, medido com o passo `hover-all` do coss-gpui).
  32. **Pintor dos emojis COLRv1 nunca destruído**: as fábricas Direct2D e
      WIC do pintor (`direct_write.rs`, `paint_glyph::PAINTER`) ficam num
      `thread_local` da thread da janela. Na thread principal, os
      destrutores desse armazenamento rodam depois que o `ExitProcess`
      desmontou o pool de threads do Windows, e soltar o dispositivo de
      software do Direct2D libera um timer desse pool que já não existe:
      o processo terminava com 0xC000000D (-1073741811) depois de fechar
      a janela, em todo app que desenhou um emoji. O pintor agora fica em
      `ManuallyDrop` (o sistema recolhe a memória ao sair). Medido com os
      roteiros de janela `chat-reply`, `history-ink` e `history-reply` do
      coss-gpui: antes, código -1073741811; com a correção, 0.
  33. **Textura externa no Windows** (`external_texture.rs`,
      `surface(ExternalTexture)`, `Window::paint_external_texture`,
      `Window::external_texture_device`): um decodificador (o Media
      Foundation do player do coss-gpui) entrega o quadro de vídeo numa
      `ID3D11Texture2D` BGRA criada no próprio dispositivo do renderizador,
      e a cena a desenha na ordem de pintura, recortada pela máscara, com
      cantos arredondados e opacidade, sem copiar para a CPU. O shader
      `surface_fragment` limita a amostragem a meio texel da borda do
      conteúdo (sem a faixa verde do macrobloco de 16 px). `surface` usa a
      mesma convenção de tamanho do `img`, para o quadro da GPU e a reserva
      em CPU ocuparem a mesma caixa. Os outros renderizadores pulam o
      primitivo. Medido com `tests/external_texture.rs` e o `media_matrix`
      do coss-gpui: pixels da borda e do centro iguais à referência, sem
      cópia por quadro.
  34. **Vídeo não é limitado em janela inativa**: com uma textura externa na
      cena, a janela inativa mantém a cadência do vídeo (como os
      navegadores); o limite de janela inativa reduzia um vídeo de 60 fps à
      metade, medido pelo relógio do player do coss-gpui.
  35. **Tipos de arquivo no seletor**: `PathPromptOptions::filters`
      (`PathPromptFilter`: nome e padrões como `*.png`) vira a caixa de
      tipos do diálogo do Windows (`SetFileTypes`, o primeiro escolhido);
      vazio, todos os arquivos, como antes. As outras plataformas ignoram.
      Quebra quem monta `PathPromptOptions { .. }` literal: acrescente
      `filters: Vec::new()`. Usado pelo "Fotos e vídeos" do Zapzap.
  36. **Escala fixa para ferramentas**: `GPUI_WINDOWS_SCALE_FACTOR` (por
      exemplo `2`) faz a janela usar essa escala no lugar da do monitor (na
      criação, no `WM_DPICHANGED` e na escala do monitor). As capturas do
      coss-gpui e do Zapzap comparam com bases a 200%; numa tela a 150% o
      texto caía meio pixel ao lado e a comparação de pixels recusava a
      captura (2160 px no lugar de 2880). Sem a variável, nada muda. Só os
      scripts das janelas camufladas a definem.
  37. **Partes de desempenho do `gpui-pre` 0.3.16 sobre o 0.3.14**: o cache de
      layout do Taffy entre quadros, o `BoundsTree` novo, os glifos do texto
      compartilhados (`ShapedGlyphs`) e o despejo das imagens paradas do atlas
      (`WindowImageAtlasCache`, aqui com teto de 24 MiB em vez de 64). O
      `App::drop_image` com `None` alcança também a janela que está sendo
      atualizada. Só o que não muda API que o GPUI Kit 0.11 usa: a versão do
      pacote continua 0.3.14. Num merge do 0.3.16 ou de um mais novo, fique com
      a versão oficial e confira só o teto do atlas.
  38. **Imagens em texturas próprias no Windows** (`directx_atlas.rs`): cada
      textura de imagem é solta assim que a imagem sai. Antes uma imagem viva
      segurava a textura inteira, com as que já tinham saído.
  39. **Cadência do monitor no Windows**: a janela é validada antes do desenho,
      não depois (o sinal do monitor que chegava durante o desenho se perdia, e
      um quadro de 4,3 ms a 240 Hz custava dois intervalos); uma espera curta
      do compositor não vira mais um `sleep` (só três seguidas); a thread do
      sinal tem prioridade alta; as tarefas da interface cedem a vez a cada
      2 ms (eram 10); e mexer o mouse não reapresenta mais por um segundo uma
      cena que não mudou.
  40. **`ListState::measure_unmeasured_some(n, tempo)`** (muda a correção 31):
      além do teto de linhas, um teto de tempo por quadro. As linhas sem medida
      são achadas direto na árvore (`Unmeasured`) e só elas são trocadas. Antes,
      a cada quadro, a lista inteira era copiada e remontada para medir oito
      linhas. Teste `test_measure_unmeasured_some_goes_outward`.
  41. **Largura mínima do texto como no navegador, onde pedida**:
      `Styled::text_min_content()`. Sob a restrição min-content, o texto dali
      mede a palavra mais larga, não o texto numa linha só. A correção 37
      tirou um acaso do 0.3.14 (a medida anterior respondia no lugar), e o
      texto solto da área que rola nos dois eixos, no coss-gpui, deixou de
      quebrar. Desligada, nada muda. Teste
      `min_content_text_is_as_wide_as_its_widest_word`.
  42. **`List` não esquece as alturas ao mudar de largura**: no primeiro
      layout e a cada largura nova, as alturas dadas
      (`reset_with_uniform_height`) e as já medidas viravam zero, e o polegar
      da barra ocupava a trilha toda até tudo ser medido de novo. Agora ficam
      como estimativa. Teste `test_known_heights_survive_a_width_change`.
  43. **A rolagem suave anda no relógio do monitor** (`Window::frame_time`): a
      posição da animação da roda saía da hora em que o quadro começava a ser
      desenhado, que varia (a 240 Hz, de 2,9 a 6,1 ms entre quadros), mas cada
      quadro fica na tela o mesmo tempo: os passos saíam desiguais e o texto
      tremia. No Windows, a cada sinal do compositor, a thread do vsync lê a
      próxima atualização do monitor (`qpcVBlank`, a intervalos exatos) e a
      entrega no pedido do quadro (`RequestFrameOptions::frame_at`). Sem esse
      relógio (testes, outras plataformas), vale a hora de agora, como antes.
      Coberto pela medida `tremor do passo` da bancada do Zapzap
      (`scripts/frontend.ps1 bench -List -Scene history -Single`).
  44. **A animação da roda continua quando linhas entram ou saem acima**
      (`ListState::splice`): a posição guardada pela animação trocava de índice
      e ela se dava por interrompida; cada página antiga que entrava parava a
      rolagem no meio. Teste no coss-gpui (`tests/list_scroll.rs`).
  45. **`ListState::anchor_cut_item_end()`** (desligado por padrão): a linha
      cortada pela borda de cima que muda de altura guarda o fim no lugar, e
      cresce para fora da tela. Sem isso, uma prévia que chegava na linha que
      entrava por cima empurrava a lista toda num quadro só. Teste no
      coss-gpui (`tests/list_scroll.rs`).
  46. **`rows_at` e `rewrap` no campo de texto** (`InputBaseState`): quantas
      linhas o texto teria noutra largura, e quebrar já na largura que o
      próximo layout vai dar. O campo pede a altura antes de saber a largura
      nova; num compositor que muda de forma, o primeiro quadro saía com a
      altura antiga. Teste no coss-gpui (`tests/composer_wrap.rs`).
  47. **Quadro novo de vídeo sem redesenhar a janela**
      (`Window::refresh_external_texture`): cada quadro de uma textura externa
      (correção 33) refazia layout, prepaint e paint da janela toda, só para
      trocar a imagem. Agora o produtor reescreve a textura que já está na
      cena, pelo contexto imediato do dispositivo da janela, e pede só a
      reapresentação da última cena. Tamanho ou posição diferentes ainda pedem
      `cx.notify()`. Teste no Disgraçord (`crates/ui/src/stage.rs`). Medido
      no Disgraçord, vídeo 1080p60 em monitor de 240 Hz: a interface foi de 12%
      para 7% de um núcleo, sem quadro perdido.
  48. **Foto no aviso do Windows** (`SystemNotification::image`): o aviso do
      sistema só levava título, texto e botões. Agora aceita uma imagem local
      (PNG ou JPEG), mostrada redonda ao lado do texto. O arquivo tem de
      existir enquanto o aviso estiver à vista; o macOS a ignora. Quebra de
      API: `image: None` nos literais de `SystemNotification`.
  49. **Mãos aberta e fechada no Windows** (`cursor.rs`): `OpenHand` e
      `ClosedHand` mostravam a seta, porque o Windows não tem esses cursores.
      Agora são desenhos nossos (`cursors/draw.py`), no tamanho dos cursores
      do sistema no monitor do ponteiro. O cursor também passa a mudar com o
      mouse capturado ou parado: o `WM_SETCURSOR`, que o aplicava, não vem
      durante um arraste. Conferido numa janela real do coss-gpui: aberta na
      alça, fechada em todo o arraste, seta depois de soltar.
  50. **Foco e clique refazem só as views afetadas** (`window.rs`, `div.rs`,
      `text.rs`): `Window::focus`, `blur`, o aperto e o soltar de qualquer
      elemento com id e as dicas chamavam `Window::refresh`, que ignora o
      cache de todas as views. Agora cada view guarda o que perguntou sobre o
      foco ao ser desenhada (`is_focused`, `contains_focused`, `focused`…) e a
      resposta; o foco muda, e só as que teriam outra resposta são refeitas. O
      clique refaz a view do elemento, e nada quando ele não tem estilo
      `active`. Novo: `Window::refresh_view`.
  51. **Leitor de tela com views em cache** (`a11y.rs`): uma view reaproveitada
      sumia da árvore, porque os nós só nasciam ao desenhá-la. Agora os nós
      dela são repetidos do quadro anterior, com o foco e as ações.
  52. **Destaque embaixo do ponteiro parado** (`div.rs`): um elemento com
      `hover` desenhado já sob o ponteiro nascia aceso e não apagava quando ele
      saía, porque a comparação partia de "sem destaque", e não do que o quadro
      pintou. O redesenho total a cada clique escondia. `group_hover` já
      comparava certo.
  53. **Barra de título em cache** (`window.rs`): as áreas de arrastar a janela e
      dos botões dela continuam valendo quando a view em que estão é
      reaproveitada. Antes, a janela só se arrastava no quadro em que a barra
      era desenhada. O oficial tem o mesmo defeito.
  54. **View em cache dentro de outra** (`view.rs`): uma view só é
      reaproveitada se o que ela guardou é do quadro anterior. Antes, desenhar
      a de fora sem cache depois de alguns quadros reaproveitados repetia
      pedaços de outra view ou derrubava o app.
  55. **Lista de alturas variáveis e a largura** (`list.rs`): mudar a largura
      só troca as linhas já medidas; as outras partes da árvore ficam como
      estão. Antes, cada quadro de um redimensionamento refazia a lista
      inteira (100 mil linhas: ~2 ms por quadro). Novos:
      `unknown_height_count` e `estimate_unknown_heights`, que dá às linhas
      sem altura a média das outras.
  56. **Arrastar a barra até o fim** (`list.rs`): numa lista alinhada pelo
      topo, o fim da trilha é o fim da lista. Antes, com alturas estimadas
      menores que as reais, as últimas linhas ficavam fora de alcance.
  57. **Limite de letras no campo** (`gpui-base`, `state.rs`):
      `set_max_length`, o `maxlength` do HTML. Do que a pessoa digita ou cola,
      entra só o que cabe, antes da validação e do desfazer; o que já estava
      não é cortado, e o programa pode passar do limite. Vale também para uma
      composição (IME) que termina sem o texto final, como ao sair do campo.
  58. **Roda animada numa lista muito alta** (`list.rs`): o passo da animação
      é somado dentro da linha do alto. Somado à posição desde o começo da
      lista, um `f32`, ele se perdia a partir de umas centenas de milhares de
      pixels, e a animação parava como se tivesse chegado à borda.
  59. **Primeiro emoji colorido fora do quadro** (`direct_write.rs`): o
      dispositivo de software do Direct2D, que leva de 10 a 30 ms, é criado
      noutra linha de execução ao abrir o app, e é um só para todas. Uma linha
      sem COM continua no desenho COLRv0.

## Fazer uma correção nova

1. Clone numa pasta temporária: `git clone https://github.com/adeuan-anjos/gpui-anjos`.
2. Durante o trabalho, aponte o `[patch]` do projeto para a pasta clonada com
   `path = "..."` para compilar sem enviar nada.
3. Um commit por correção na `main`, explicando o problema e como foi medido;
   acrescente a correção à lista acima.
4. `git push`, volte o `[patch]` para `git = ...`, rode
   `cargo update -p gpui-pre -p gpui-pre-windows -p gpui-base` no projeto e apague o clone.

## Atualizar para uma versão nova do GPUI (merge)

Nunca reescreva a `main` (sem rebase, amend ou force-push): os `Cargo.lock`
dos projetos apontam para commits dela. Versões novas entram por merge.

1. Clone este repositório numa pasta temporária.
2. Num projeto, suba a versão do `gpui-kit` e rode `cargo fetch`; os pacotes
   novos ficam em `~/.cargo/registry/src/*/gpui-pre-<versão>`,
   `gpui-pre-windows-<versão>`, `gpui-pre-apple-<versão>` e
   `gpui-pre-wgpu-<versão>` (o erro do patch é esperado até o passo 5).
3. `git checkout upstream`, troque as pastas `gpui-pre/`, `gpui-pre-windows/`,
   `gpui-pre-apple/` e `gpui-pre-wgpu/` pelas cópias novas (remova
   `.cargo_vcs_info.json` e `.cargo-ok`) e faça o commit
   `Base: gpui-pre, gpui-pre-windows, gpui-pre-apple e gpui-pre-wgpu <versão>`.
   O `gpui-pre-apple` traz em `vendor/gpui/src` uma cópia de arquivos do
   `gpui-pre` (o `build.rs` gera dela o cabeçalho dos shaders Metal): no
   merge, a struct `Shadow` de `vendor/gpui/src/scene.rs` tem de continuar
   igual à de `gpui-pre/src/scene.rs`.
4. `git checkout main` e `git merge upstream`.
5. Conflitos: mantenha a intenção de cada correção da lista acima. Se o GPUI
   oficial passou a resolver um ponto, fique com a versão oficial e tire o
   item da lista.
6. Confira no coss-gpui, com o `[patch]` apontando para a pasta clonada:
   - `cargo clippy --workspace -- -D warnings` e `cargo test -p coss-gpui --lib`;
   - `COSS_DOCS_MEASURE=1` na documentação: cada rótulo do Button deve ficar a
     no máximo ~0,3 px do Chrome (a diferença restante vem de DirectWrite ×
     HarfBuzz em alguns pares de kerning);
   - `tools/parity/shot.ps1` + `measure.ps1 span`: larguras dos botões iguais
     às do Chrome em pixel físico (140/112/132/148/168 a 200%).
7. `git push origin main upstream`, volte o `[patch]` para `git = ...` e rode
   `cargo update -p gpui-pre -p gpui-pre-windows -p gpui-base` em cada projeto.

O passo a passo completo, para agentes, está na skill `gpui-anjos` do
coss-gpui (`.claude/skills/gpui-anjos/SKILL.md`).

Testes internos do `gpui-pre` não rodam a partir do pacote publicado (faltam
dependências de teste do repositório do Zed); a cobertura do comportamento
fica nos testes e medições do coss-gpui.

## Licença

Apache-2.0, como o GPUI (veja `gpui-pre/LICENSE-APACHE`).

## Licença

Apache-2.0, a mesma do GPUI e do `gpui-base` (`LICENSE`). As origens e o aviso do
Chromium estão em `THIRD_PARTY_NOTICES.md`.
