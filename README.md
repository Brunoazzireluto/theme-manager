# Theme Manager (Rust)

Um gerenciador de temas e seletor overlay rápido, minimalista e independente escrito em **Rust** com `egui`/`eframe`.
Compatível nativamente com o **Omarchy (Arch Linux + Hyprland)** e com distribuições customizadas como **Fedora (Hyprland + Quickshell)**.

---

## Recursos

- **Overlay Limpo e Rápido:** Janela flutuante translúcida sem bordas ou botões extras, integrada ao tema ativo do sistema (`colors.toml`).
- **Navegação por Modos:** Alterne facilmente entre **Temas**, **Wallpapers** e **Instalação** via tecla `Tab` ou atalhos diretos (`1`, `2`, `3`).
- **Visualizador de Temas:** Grade de cards com preview (`preview.png`), nome e amostra das paletas de cores.
- **Visualizador de Wallpapers:** Navegue pelos papéis de parede do tema ativo ou explore todos os temas com carregamento assíncrono em segundo plano e cache em disco.
- **Instalador Git com Sanitização:** Clone novos temas informando a URL do Git com validação de segurança e remoção de scripts indesejados.
- **Engine em Camadas:**
  - *No Omarchy:* Executa diretamente `omarchy-theme-set` e `omarchy-theme-bg-set`.
  - *No Fedora:* Executa scripts `theme-set` e `wallpaper-set` se existirem.
  - *Fallback Standalone:* Atualiza symlinks de estado (`~/.local/state/omarchy/current/theme`), aplica wallpaper via `swww`/`hyprpaper` e dispara hooks locais.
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
```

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
