# UI: cores do sistema, transparência e remoção das abas

Data: 2026-12-07
Status: aguardando aprovação

## Intenção

Fazer o overlay parecer parte do Omarchy: sem barra de abas/botões de ação,
usando a paleta do tema atual e com fundo semitransparente.

## Decisões

1. **Um modo por janela (escolha do usuário).**
   A barra `[1] Temas / [2] Wallpapers / [3] Instalar` e os atalhos `1/2/3`
   são removidos. O modo é fixado na abertura pelos flags que já existem:
   `--themes` (padrão), `--wallpapers`, `--install [URL]`.
   `Esc` e `Super+W` fecham a janela.
   O campo de busca continua visível; o checkbox "Todos os temas" continua
   apenas no modo Wallpapers.

2. **Paleta do tema do sistema.**
   Novo módulo `theme::palette` lê
   `~/.local/state/omarchy/current/theme/colors.toml` e expõe:
   `background`, `foreground`, `muted`, `accent`, `selection`, `red`, `green`,
   `lighter_background`. Se o arquivo não existir ou uma chave faltar, cai
   nos valores atuais (fundo `#181825`, texto claro, accent azul).
   A paleta alimenta `egui::Visuals` (texto, seleção, hover) e é passada para
   as views, substituindo os `Color32::from_rgb(...)` fixos:
   - cartão normal: `lighter_background` translúcido + borda `selection`;
   - cartão selecionado: borda `accent` (2 px);
   - "✔ Atual"/"✔ Ativo": `accent`;
   - textos fracos: `muted`; erros: `red`.

3. **Transparência.**
   Janela `with_transparent(true)`, `with_decorations(false)`,
   `with_resizable(false)`.
   O fundo do painel usa `background` com alpha ~0.88; textos permanecem
   opacos. A regra do Hyprland (float/center/960x640/pin) é mantida.
   Blur depende do Hyprland do usuário e fica documentado no README, não é
   controlado pelo app.

4. **Integração no Hyprland.**
   Adicionar em `~/.config/hypr/bindings.lua` atalhos que não conflitam com
   os padrões do Omarchy:
   - `Super+Alt+T` → `omarchy-theme-manager --themes`
   - `Super+Alt+B` → `omarchy-theme-manager --wallpapers`
   - `Super+Alt+I` → `omarchy-theme-manager --install`

5. **Documentação.**
   Atualizar `--help`, `README.md` (modos por CLI, novos atalhos, sem abas,
   transparência) e a regra do Hyprland.

## Não-objetivos

- Trocar cores ao vivo enquanto a janela está aberta (reabrir recarrega).
- Controlar blur/opacidade do compositor pelo app.
- Manter as abas ou qualquer botão de fechar.

## Testes

- Teste unitário do parser da paleta (TOML completo, chaves faltando, arquivo
  inexistente → fallback).
- `cargo test` e `cargo build --release` verdes.
- Abrir cada modo e confirmar janela mapeada, 960x640, flutuante.
- Confirmar transparência: superfície Wayland sem região opaca e screenshot
  mostrando o wallpaper através do fundo.
- Fechar com `Super+W` e `Esc`.

## Riscos

- Transparência com backend glow/Wayland pode renderizar fundo preto em
  alguns drivers; fallback documentado é a regra `opacity` do Hyprland.
- `colors.toml` ausente/corrompido não pode impedir a abertura: fallback
  garante que o app sempre abre.
