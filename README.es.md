# ara1983 · Texture and Mouthfeel Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Crujiente, cremoso, masticable — diseña el bocado capa a capa.**

## Qué hace

Un laboratorio de textura: puntúa crujiente, cremoso, masticable, jugoso y tierno de 0 a 10, suma contraste caliente/frío y recibe puntuación de contraste, veredicto de equilibrio, textura dominante, lo que falta, orden sugerido de capas y correcciones para bocados empapados, monótonos o pesados.

## Demo (determinista, sin conexión)

```bash
./bin/ara1983 demo
./bin/ara1983 texture exemplo/texture.json
```

```json
{
  "contrast_score": 60,
  "balance": "lively",
  "total": 29,
  "dominant": "crisp",
  "missing": [],
  "layer_order": [
    "crisp",
    "juicy",
    "creamy",
    "tender",
    "chewy"
  ],
  "suggestions": [],
  "warnings": []
}
```

![Captura de la interfaz](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1983 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1983 serve        # http://127.0.0.1:19830
./bin/ara1983 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1983","porta":19830}` |
| `GET /api/demo` | resultado determinista de la demo |
| `POST /api/texture` | cálculo principal, cuerpo JSON como `exemplo/texture.json` |

Todos los endpoints son JSON local; nada sale de tu máquina.

## Pruebas

```bash
make check
```

Las pruebas cubren los cálculos del núcleo, la validación, el determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres README.

## Privacidad

Local-first: escucha solo en 127.0.0.1, cero dependencias, sin CDN, sin telemetría, sin red externa.

## Límites honestos

Heurística de diseño para emplatado e ideas de receta, no medición de ciencia sensorial: la sensación real depende de temperatura, grasa, tamaño de partícula y de quien come. Monta un bocado y prueba.

## Licencia

MIT © 2026 allyxzs
