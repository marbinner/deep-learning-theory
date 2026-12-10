---
type: assumption
summary: "The attention of every head is hard: each position attends to a single other position, with weight one."
axis: architecture
source: "[[hahn2020theoretical]]"
locator: "Section 3"
review: draft
---

A **hard-attention transformer** is one in which the attention of every head puts all its weight on a single position: the output of the head at position $i$ is the value of the one position $j$ that position $i$ attends to, chosen by the largest score, with no averaging over several positions. Ties are broken by a fixed rule. The activation functions, the number of layers and heads, and the magnitudes of the parameters are unrestricted.

```quote
In the hard attention variant Pérez et al. (2019), one takes the actual maximum attention values:
$\hat{a}_{i,j}^{(k,h)}=\delta_{j,\argmax_{j^{\prime}}a_{i,j^{\prime}}^{(k,h)}}$. [...] When there are multiple positions with maximal attention weight, we will assume that the one occurring first in the sequence is chosen. [...] To keep the results maximally general, our analysis will use combinatorial arguments and make no assumption about, e.g., activation functions and the norms of parameter matrices.
```

## Remarks

- Hard attention is the idealization in which attention is a selection: position $i$ reads one position $j$, and the read is exact. It is the setting in which [[A hard-attention transformer cannot model Parity or 2Dyck]] is proved.
- Softmax attention is not hard attention: its weights are strictly between $0$ and $1$ and every position contributes. The soft-attention limitations of [[hahn2020theoretical]] are weaker and asymptotic, and are stated in [[A soft-attention transformer converges to chance on Parity and stays separated on 2Dyck]].
- [[merrill2022saturated]] study a middle ground, [[Saturated transformer (definition)]], in which attention averages uniformly over a chosen subset of positions.
