# 0001 · Aplicación nativa con .NET y Avalonia

- **Estado:** Rechazada (en su lugar, [0002](0002-tauri-con-nucleo-en-rust.md))
- **Fecha:** 2026-12-01

## Contexto

El primer planteamiento fue una aplicación **nativa de Windows** para ver las ramas de un repositorio, como la vista
central de GitKraken. Lo difícil no es la ventana, sino pintar un grafo de miles de commits con scroll fluido y
leer el historial deprisa.

## Decisión

Se estudió esta pila y no se adoptó:

- C# con .NET 10 (LTS).
- Avalonia 11 para la interfaz: XAML y MVVM como WPF, pero dibuja con Skia, acelera por GPU y también corre en Linux y
  macOS. El grafo sería un control propio que sobrescribe `Render()`.
- `git log --format=…` lanzado como proceso y parseado, para leer el historial con todo lo que soporta git.
- Núcleo `Delfos.Core` (lectura, modelo y carriles) separado de `Delfos.App`, con xUnit.

## Alternativas descartadas

Las que se compararon con Avalonia en aquel momento:

- **WinUI 3.** El más "Windows", pero el empaquetado es engorroso y dibujar a medida (Win2D) es menos cómodo.
- **WPF.** Válido y maduro, pero estancado; Avalonia es su sucesor moderno.
- **Electron.** No es nativo y pesa cientos de megas (es lo que usa GitKraken).

## Consecuencias

Por qué se rechazó al replantear el requisito de "nativo":

- **En contra.**
  - Dejar la interfaz tan pulida como GitKraken (etiquetas, sombras, transiciones, temas) cuesta bastante más en XAML
    que en CSS.
  - El runtime de .NET y Skia hacen la aplicación más pesada que un binario de Rust con la WebView del sistema.
  - Parsear la salida de `git log` funciona, pero cada campo nuevo es otro formato que mantener.
- **A favor (lo que se pierde).** Un solo lenguaje y sin puente entre procesos; texto y controles de escritorio sin
  WebView.

## Cuándo revisarla

Si la WebView (WebView2) diera problemas serios de distribución o de memoria en los equipos donde se usa Delfos, una
interfaz nativa volvería a tener sentido. Entonces se compararía Avalonia con una interfaz en Rust (egui o Slint)
sobre el mismo `delfos-core`.
