# Theme Manager (Rust)

Um gerenciador de temas e seletor overlay rápido, minimalista e independente escrito em **Rust** com `egui`/`eframe`.
Compatível nativamente com o **Omarchy (Arch Linux + Hyprland)** e com setups customizados como **Fedora (Hyprland + [Noctalia](https://docs.noctalia.dev))**.

---

## Recursos

- **Overlay Limpo e Rápido:** Janela flutuante translúcida sem bordas ou botões extras, integrada ao tema ativo do sistema (`colors.toml`).
- **Navegação por Modos:** Alterne facilmente entre **Temas**, **Wallpapers** e **Instalação** via tecla `Tab` ou atalhos diretos (`1`, `2`, `3`).
- **Visualizador de Temas:** Grade de cards com preview (`preview.png`), nome e amostra das paletas de cores.
- **Visualizador de Wallpapers:** Navegue pelos papéis de parede do tema ativo ou explore todos os temas com carregamento assíncrono em segundo plano e cache em disco.
- **Instalador Git com Sanitização:** Clone novos temas informando a URL do Git (apenas `https://` ou SSH) com validação de segurança e remoção de scripts indesejados. O clone é feito numa pasta temporária: se falhar, ou se o repositório não tiver `colors.toml`, o tema já instalado continua intacto.
- **Exportação para Noctalia:** `theme-manager export-noctalia <tema>` converte o `colors.toml` (formato nomeado atual ou legado `color0`–`color15`) numa paleta da Noctalia.
- **Engine em Camadas:**
  - *No Omarchy:* Executa diretamente `omarchy-theme-set` e `omarchy-theme-bg-set`.
  - *No Fedora:* Executa scripts `theme-set` e `wallpaper-set` se existirem.
  - *Fallback Standalone:* Atualiza symlinks de estado (`~/.local/state/omarchy/current/theme`), aplica wallpaper via `swww`/`hyprpaper` e dispara os hooks executáveis de `hooks/theme-set.d/` em ordem alfabética.
  - Se o comando de aplicação falhar, uma notificação (`notify-send`) informa o erro.
- **Teclado:** Navegue com as setas direcionais (`←`, `→`, `↑`, `↓`), busque pelo nome digitando no campo de busca e aplique instantaneamente com `Enter`.

---

## Teclas de Atalho

| Tecla | Ação |
|---|---|
| `Tab` | Alternar modo (Temas ➔ Wallpapers ➔ Instalar) |
| `1` / `2` / `3` | Ir diretamente para Temas, Wallpapers ou Instalar |
| `Setas` | Navegar pela grade de cartões |
| `Enter` | Aplicar seleção e fechar |
| `Esc` / `Super+W` | Fechar o overlay |

---

## Opções de Linha de Comando (CLI)

```bash
theme-manager               # Abre no modo padrão (Temas)
theme-manager --themes      # Modo de seleção de temas
theme-manager --wallpapers  # Modo de seleção de wallpapers
theme-manager --install     # Modo de instalação via Git (opcional: informar URL)
theme-manager --help        # Exibe ajuda

# Converte o colors.toml do tema numa paleta da Noctalia (v5) e imprime o caminho gerado
theme-manager export-noctalia tokyo-night                 # → ~/.config/noctalia/palettes/tokyo-night.json
theme-manager export-noctalia tokyo-night --output ./out  # diretório alternativo
```

### Variáveis de ambiente

| Variável | Efeito |
|---|---|
| `THEME_MANAGER_BACKEND` | Força o backend de aplicação: `omarchy`, `fedora` ou `standalone` (por padrão é detectado pelo `PATH`). |
| `THEME_MANAGER_STATE_DIR` | Diretório de estado do tema atual (padrão: `~/.local/state/omarchy/current`, com `theme`, `theme.name` e `background`). |
| `NOCTALIA_CONFIG_HOME` / `XDG_CONFIG_HOME` | Usados pelo `export-noctalia` para achar o diretório `palettes/` da Noctalia. |

---

## Fedora + Noctalia

No modo Fedora o overlay chama `theme-set <tema>` e `wallpaper-set <arquivo>`. Para que o overlay continue mostrando o tema e o wallpaper atuais, esses scripts devem manter o diretório de estado (`theme`, `theme.name`, `background`). Exemplo de `theme-set`:

```bash
#!/usr/bin/env bash
set -euo pipefail
theme="$1"
dir="$HOME/.config/omarchy-fedora/themes/$theme"
state="${THEME_MANAGER_STATE_DIR:-$HOME/.local/state/omarchy/current}"
[[ -f "$dir/colors.toml" ]] || { echo "tema inválido: $theme" >&2; exit 1; }

theme-manager export-noctalia "$theme" >/dev/null
noctalia msg color-scheme-set custom "$theme"

mkdir -p "$state"
ln -sfn "$dir" "$state/theme"
printf '%s' "$theme" > "$state/theme.name"

bg=$(find "$dir/backgrounds" -maxdepth 1 -type f 2>/dev/null | sort | head -1)
if [[ -n "$bg" ]]; then wallpaper-set "$bg"; fi
```

E o `wallpaper-set`:

```bash
#!/usr/bin/env bash
set -euo pipefail
state="${THEME_MANAGER_STATE_DIR:-$HOME/.local/state/omarchy/current}"
noctalia msg wallpaper-set "$1"
mkdir -p "$state" && ln -sfn "$1" "$state/background"
```

A paleta gerada usa o mesmo mapeamento ANSI dos templates do Omarchy (`black = background`, `bright black = muted`, `white = foreground`, ...), então o terminal fica igual nos dois sistemas. Os demais apps (Hyprland, Ghostty, btop, GTK) podem ser temados pelos [templates da Noctalia](https://docs.noctalia.dev/noctalia/v5.6.0/theming/templates/).

---

## Integração com Hyprland

Adicione as regras de janela ao seu arquivo `hyprland.conf` ou `hyprland.lua`:

```lua
-- Regra para hyprbars não injetar barra de título
hl.window_rule({ match = { class = "^theme-manager$" }, ["hyprbars:no_bar"] = true })

-- Regra de janela flutuante, centralizada e translúcida
o.window("theme-manager", { float = true, center = true, size = { 960, 640 }, pin = true, opacity = "0.90 0.85" })
```

---

## Compilação e Instalação

```bash
# Compilar versão de release otimizada
cargo build --release

# Instalar no diretório local de binários
cp target/release/theme-manager ~/.local/bin/
```
