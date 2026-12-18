# ara1983 · Texture and Mouthfeel Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Crocante, cremoso, mastigável — desenhe a mordida camada a camada.**

## O que faz

Um laboratório de textura: pontue crocante, cremoso, mastigável, suculento e macio de 0 a 10, some contraste quente/frio e receba pontuação de contraste, veredito de equilíbrio, textura dominante, o que falta, ordem sugerida das camadas e correções para mordidas encharcadas, monótonas ou pesadas.

## Demo (determinística, offline)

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

![Print da interface](assets/print.png)

Gráfico gerado pela própria ferramenta (`./bin/ara1983 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1983 serve        # http://127.0.0.1:19830
./bin/ara1983 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1983","porta":19830}` |
| `GET /api/demo` | resultado determinístico da demo |
| `POST /api/texture` | cálculo principal, corpo JSON como `exemplo/texture.json` |

Todos os endpoints são JSON local; nada sai da sua máquina.

## Testes

```bash
make check
```

Os testes cobrem os cálculos do núcleo, validação, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Local-first: escuta só em 127.0.0.1, zero dependências, sem CDN, sem telemetria, sem rede externa.

## Limites honestos

Heurística de design para empratamento e brainstorm de receita, não medição de ciência sensorial: a sensação real depende de temperatura, gordura, tamanho de partícula e de quem come. Monte uma mordida e prove.

## Licença

MIT © 2026 allyxzs
