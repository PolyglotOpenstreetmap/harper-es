# Harper en español: instalación y uso

Harper revisa la ortografía y la gramática en su propio ordenador y no envía su texto a ninguna parte. El Harper
oficial solo sabe inglés. Este módulo añade el español. Las palabras proceden de los diccionarios de
[RLA-ES](https://github.com/sbosio/rla-es), los mismos que usa LibreOffice; las reglas para el español están en este
proyecto.

Es una versión temprana y no oficial. Ni RLA-ES ni Harper la han revisado.

## ¿Qué revisa?

- **Ortografía**, con las palabras de todos los países hispanohablantes: *tenés* y *tenéis* valen por igual. También
  reconoce palabras que no están en la lista pero se forman con regularidad, como *permítame*, *bellísimo* o *antirrobo*.
- **Tildes** que dependen de la frase: *tu eres*, *para mi*, *no se si*, *¿Donde estás?*. Admite *solo* y *sólo*, *este*
  y *éste*.
- **Gramática**: *hubieron muchos*, *ha echo*, *haber si*, *padres y hijos*, *la agua*, *este área*, *a el*, *pienso de
  que*.
- **Expresiones**: *contra más*, *a grosso modo*, *la primer vez*, *detrás mío*, *te hecho de menos* y otras.
- **Signos, espacios y mayúsculas**: *¿* y *¡* que faltan, palabras repetidas, espacios junto a los signos y las
  unidades, *5 de Mayo de 2024*.

Cada regla se puede desactivar por separado.

El módulo no encuentra todos los errores, ni mucho menos. Es prudente: prefiere callar a señalar algo correcto.

## ¿Qué necesita?

1. `harper-es.wasm`, de la página Releases de este proyecto.
2. Un Harper que pueda cargar módulos de idioma. El Harper oficial todavía no puede. Los programas que sí pueden
   (`harper-ls` para editores y `harper-cli` para la línea de órdenes, para Linux y Windows) están en las
   [versiones de harper-sk](https://github.com/sk-spell/harper-sk/releases), con un nombre que empieza por `tools-v`.
   No incluyen el eslovaco y funcionan con cualquier módulo de idioma. También puede compilarlos usted a partir de
   [Dronakurl/harper](https://github.com/Dronakurl/harper/tree/feature/language-plugins).

Todavía no hay extensiones para Firefox, Thunderbird y Chrome con el español incluido.

## Instalación

Descomprima `harper-cli` y `harper-ls` en una carpeta que esté en el PATH e instale el módulo:

    harper-cli plugin install harper-es.wasm
    harper-cli plugin list

La segunda orden muestra `es Español`. Para revisar un archivo:

    harper-cli lint --language es texto.txt

## Editores

Cualquier editor que admita servidores de lenguaje puede usar `harper-ls`, que reconoce el idioma de los documentos de
diez palabras o más. Los textos más cortos se revisan en el idioma de `fallbackLanguage`, que es el inglés si no
indica `es`:

    { "harper-ls": { "language": "auto", "fallbackLanguage": "es" } }

En Kate, eso va en Preferencias, Configurar Kate, Cliente LSP, Preferencias del servidor del usuario, dentro de
`"settings"` del servidor `harper-ls` (orden `["harper-ls", "--stdio"]`).

## Desinstalación

    harper-cli plugin remove es

## Errores y sugerencias

- Si falta una palabra o está mal escrita en la lista, comuníquelo a
  [RLA-ES](https://github.com/sbosio/rla-es/issues), que es donde se mantiene.
- Si se señala una frase correcta, falta una regla o algo no funciona, comuníquelo a este proyecto. Incluya la frase
  entera.
