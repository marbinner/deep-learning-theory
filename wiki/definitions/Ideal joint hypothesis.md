---
type: definition
kind: object
summary: The hypothesis in the class that minimizes the sum of its source and target errors, and the value of that combined error.
source: "[[Ben-David et al. 2010]]"
locator: "Definition 2"
uses: ["[[Source and target domains]]"]
review: draft
---

For a pair of [[Source and target domains|source and target domains]] and a hypothesis class $\mathcal{F}$, the **ideal joint hypothesis** is the hypothesis that minimizes the sum of its source and target risks,

$$h^\star = \arg\min_{h \in \mathcal{F}} \bigl( R_0(h) + R_1(h) \bigr),$$

and its **combined error** is

$$\omega = R_0(h^\star) + R_1(h^\star).$$

```quote
Definition 2 The ideal joint hypothesis is the hypothesis which minimizes the combined error $h^* = \arg\min_{h \in H} \epsilon_S(h) + \epsilon_T(h)$. We denote the combined error of the ideal hypothesis by $\lambda = \epsilon_S(h^*) + \epsilon_T(h^*)$.
```

> [!notation]
> - $\omega$ — the combined error of the ideal joint hypothesis: the sum of its source and target risks.

## Remarks

- The source writes the combined error as `\lambda`; here it is $\omega$, because $\lambda$ is the strength of a penalty throughout the wiki.
- The combined error is small exactly when one hypothesis performs well on both domains; the bound of [[Target error is bounded by source error, H-divergence and joint error]] adds it to the source error and the divergence.
