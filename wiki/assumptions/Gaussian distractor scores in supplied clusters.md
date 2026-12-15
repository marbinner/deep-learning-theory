---
type: assumption
summary: "The distractor scores are Gaussian: each cluster has one shared factor and each token one specific factor, with correlation rho between two tokens of a cluster, the number of clusters and their size growing exponentially with the dimension."
axis: [data, regime]
uses: ["[[Scaled dot-product attention]]"]
source: "[[park2026multiplicity]]"
locator: "Section 2, Eqs. (1)-(2)"
review: draft
---

The distractor scores of one retrieval step are Gaussian, organized in two levels. The ambient dimension $d$ tends to infinity. There are $M_{d}$ clusters of $\mathrm{K}_{d}$ tokens, with the number of clusters and the number of tokens per cluster growing exponentially in $d$ at rates $\alpha_{1}$ and $\alpha_{2}$, and the score of the distractor token with cluster index $a$ and token index $j$ is

$$\mathrm{X}_{aj}=\sqrt{\rho d}\,G_{a}+\sqrt{(1-\rho)d}\,\mathrm{H}_{aj},$$

where $0<\rho<1$ and the cluster factors $G_{a}$ and the token factors $\mathrm{H}_{aj}$ are mutually independent standard normal variables. Every score is then marginally $N(0,d)$, two tokens of the same cluster have correlation $\rho$, and tokens of different clusters are independent. Alongside them stands one planted item of score $\mathrm{X}_{\star}$ with $\mathrm{X}_{\star}/d\xrightarrow{\mathbb{P}}s\in\mathbb{R}$, the planted item's asymptotic score advantage on the order-$d$ scale; $\mathrm{X}_{\star}$ need not be independent of the distractors. Retrieval means that the attention mass $A_{\star}$ of the planted item tends to $1$ in probability. The scores can be realized as query–key dot products with a deterministic query of norm $\sqrt{d}$, and the inverse temperature $\beta$ of the softmax equals the sharpening factor of the conventional scaled dot product divided by $\sqrt{d}$.

> [!notation]
> - $a$ — the index of a distractor cluster: $a = 1, \dots, M_{d}$.
> - $\alpha_{1}$ — the exponential growth rate of the number of clusters: $d^{-1}\log M_{d}\to\alpha_{1}$.
> - $\alpha_{2}$ — the exponential growth rate of the multiplicity within a cluster: $d^{-1}\log \mathrm{K}_{d}\to\alpha_{2}$.
> - $\alpha$ — the sum $\alpha_{1}+\alpha_{2}$: the exponential growth rate of the total number of distractors.
> - $\rho$ — the correlation between the scores of two tokens of the same cluster, $0<\rho<1$.
> - $M_{d}$ — the number of distractor clusters.
> - $N_{d}$ — the total number of distractor tokens, $M_{d}$ times the number in every cluster.
> - $\mathrm{X}_{aj}$ — the score of the distractor token with token index $j$ in the cluster with cluster index $a$. The source writes the score `X_{aj}`, which this wiki gives to the training-input matrix, so the note writes the score upright.
> - $G_{a}$ — the shared Gaussian factor of the cluster with index $a$: it shifts every score in the cluster together.
> - $\mathrm{H}_{aj}$ — the token-specific Gaussian factor of the token $(a,j)$: it distinguishes the tokens within a cluster. The source writes it `H_{aj}`, which this wiki gives to the Hessian, so the note writes the factor upright.
> - $\mathrm{K}_{d}$ — the number of tokens in every cluster. The source writes `m_{d}`, which this wiki gives to the width of a hidden layer, so the note writes it upright, and with the letter `K` because `m` is the width and would read as the width.
> - $\mathrm{X}_{\star}$ — the score of the planted, relevant item. The source writes `X_{*}`, with the star above the line; this note writes `_\star`, the wiki's spelling.
> - $s$ — the planted item's asymptotic score advantage, $\mathrm{X}_{\star}/d\xrightarrow{\mathbb{P}}s$.
> - $A_{\star}$ — the attention mass that the planted item receives. The source writes `A_{*}`.
> - $\beta$ — the inverse temperature of the softmax: larger $\beta$ means sharper attention. It equals the sharpening factor of conventional scaled dot-product attention divided by $\sqrt{d}$, so a fixed $\beta$ is not fixed conventional scaling.

```quote
The ambient dimension is $d$, and we study the high-dimensional limit $d\to\infty$ through integers. A distractor is indexed by a pair $(a,j)$: the index $a$ identifies its cluster and $j$ identifies the token within that cluster. There are $M_{d}$ clusters and $m_{d}$ tokens in every cluster, where

[...]

Thus $\alpha_{1}$ is the exponential growth rate of the number of distinct clusters, $\alpha_{2}$ is the exponential growth rate of the multiplicity within each cluster, and the total number of distractors is $N_{d}=M_{d}m_{d}\asymp e^{\alpha d}$.

[...]

To represent similarity inside a cluster, assign to each cluster a shared Gaussian factor $G_{a}$ and to each token a token-specific Gaussian factor $H_{aj}$. All of these variables are mutually independent $N(0,1)$ random variables, and the distractor score is

[...]

Hence each $X_{aj}$ is marginally $N(0,d)$, two different tokens in the same cluster have covariance $\rho d$ (and correlation $\rho$), and tokens in different clusters are independent.

[...]

Thus a negative limiting right-hand side gives retrieval, while a positive limit gives failure. We assume only $X_{\star}/d\xrightarrow{\mathbb{P}}s\in\mathbb{R}$: the constant $s$ is the planted item’s asymptotic score advantage on the order-$d$ scale. We do not require $X_{\star}$ to be independent of the distractors. Retrieval means $A_{\star}\xrightarrow{\mathbb{P}}1$, and all probability statements refer to the score ensemble.
```

## Remarks

- The condition is the data and regime half of the setting of [[park2026multiplicity]]: it fixes the law of the scores and which sizes grow, and leaves the intervention — ordinary softmax, count correction or averaging — to the result that uses it.
- The endpoints give the intuition the source states: $\rho=0$ makes all distractor scores independent, and $\rho=1$ makes the tokens within a cluster exact score duplicates ([[park2026multiplicity]], Section 2).
- The planted item is a singleton: it forms its own group of one, so group size alone reveals its location in the basic model. [[park2026multiplicity]] adds exponentially many singleton distractors in Corollary 6 to remove that shortcut.
- The scores need not come from learned keys: the source notes that a learned query depending on these keys need not satisfy the assumed law (Section 2).