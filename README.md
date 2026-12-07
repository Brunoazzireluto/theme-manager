# Omarchy Theme Manager (Rust)

Um gerenciador de temas e seletor overlay rápido e independente escrito em **Rust** com `egui`/`eframe`.
Projetado para ser compatível tanto com o **Omarchy (Arch Linux + Hyprland)** quanto com instalações customizadas do **Fedora (Hyprland + Quickshell)**.

---

## Recursos

- **Visualizador e Seletor de Temas:** Grid responsivo com preview (`preview.png`), nome do tema e amostra das cores da paleta (`colors.toml`).
- **Visualizador e Seletor de Wallpapers:** Navegue pelos wallpapers do tema ativo ou de todos os temas instalados, com miniaturas cacheadas em disco para rolagem fluida em 60 FPS.
- **Instalador de Temas via Git:** Clone temas diretamente de repositórios Git, com dedução automática do nome e sanitização de segurança (remoção de arquivos `.lua` e scripts potencialmente maliciosos).
- **Engine em Camadas:**
  - *No Omarchy:* Executa nativamente `omarchy-theme-set` e `omarchy-theme-bg-set`.
  - *No Fedora:* Executa seus scripts `theme-set` e `wallpaper-set` se existirem.
  - *Fallback Standalone:* Atualiza symlinks de estado (`~/.local/state/omarchy/current/theme`), aplica wallpaper via `swww` / `hyprpaper` e roda hooks em `hooks/theme-set.d/`.
- **Experiência One-Shot Launcher:** Abre instantaneamente, navega pelo teclado e fecha imediatamente após a seleção (ou com `Esc`).

---

## Teclas de Atalho

| Tecla | Ação |
|---|---|
| `Esc` | Fechar o seletor imediatamente |
| `1` | Aba de Temas |
| `2` | Aba de Wallpapers |
| `3` | Aba de Instalação Git |
| `Setas (← →)` | Navegar pelos cards |
| `Enter` | Aplicar tema/wallpaper e fechar |
| Digitação | Filtrar / buscar pelo nome |

---

## Instalação e Compilação

```bash
# Compilar em modo release
cargo build --release

# Binário gerado em target/release/omarchy-theme-manager
# Copiar para o PATH local:
cp target/release/omarchy-theme-manager ~/.local/bin/
```

---

## Integração com Hyprland

Adicione a regra de janela ao seu `~/.config/hypr/hyprland.conf`:

```conf
# Regra para janela flutuante estilo overlay/spotlight
windowrulev2 = float, class:^(omarchy-theme-manager)$
windowrulev2 = center, class:^(omarchy-theme-manager)$
windowrulev2 = size 960 640, class:^(omarchy-theme-manager)$
windowrulev2 = pin, class:^(omarchy-theme-manager)$
windowrulev2 = stayfocused, class:^(omarchy-theme-manager)$

# Atalho de teclado para abrir o seletor (exemplo: Super + T)
bind = $mainMod, T, exec, omarchy-theme-manager
# Atalho para abrir direto nos wallpapers (exemplo: Super + Shift + W)
bind = $mainMod SHIFT, W, exec, omarchy-theme-manager --wallpapers
```

---

## Opções de Linha de Comando

```bash
omarchy-theme-manager [OPÇÕES]

Opções:
  -t, --themes          Abre na aba de Temas (padrão)
  -w, --wallpapers      Abre na aba de Wallpapers
  -i, --install [URL]   Abre na aba de Instalação (opcionalmente preenche a URL)
  -h, --help            Exibe a ajuda
```
