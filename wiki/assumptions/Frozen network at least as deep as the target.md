---
type: assumption
axis: regime
summary: The frozen network has at least as many layers as the target network it is adapted to.
source: "[[zeng2024expressive]]"
locator: "Section 3.1"
review: draft
---

The frozen network has depth $L$ and the target network has depth $\bar L$, with $\bar L \le L$. The paper uses this to partition the layers of the frozen network into $\bar L$ consecutive blocks, one for each layer of the target network.

```quote
As noted in Sec. 2, it is common for the pretrained model to be larger than necessary. Therefore, we focus on a setting where the frozen model is deeper than the target model, i.e., $L\geq{\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{L}}$.
```

> [!notation]
> - $\bar L$ — the depth of the target network.

## Remarks

- The paper writes the target depth as `\bar L`; this note keeps that letter.
- The condition is about the relation of the two depths, not about their sizes: it says nothing about how wide the networks are or how many samples are used.
