---
type: result
summary: On sequences with a hidden causal tree, the population gradient on the first attention layer compares earlier positions by a chi-squared dependence on the token, which is largest at the token's parent and zero for a token without a parent.
rigor: proved
kind: lemma
provenance: published
source: "[[nichani2024transformers]]"
locator: "Lemmas 3, 5 and 6; Section 5.1.2, Eqs. (25) to (31); proofs in Appendix D"
assumes: ["[[Random sequences with a latent causal tree]]", "[[Symmetric non-degenerate prior over transition matrices]]", "[[Two attention layers reduced to a position matrix and a token matrix]]", "[[Cross-entropy with a small constant added to the predicted probabilities]]", "[[Effective sequence length far above the alphabet size]]"]
independent-of: [initialization, algorithm]
uses: ["[[Chi-squared divergence]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]", "[[Induction heads]]", "[[Birth of an induction head]]"]
review: draft
---

Take [[Random sequences with a latent causal tree|random sequences with a latent causal tree]] with a [[Symmetric non-degenerate prior over transition matrices|symmetric and non-degenerate prior]] of margin $\gamma$, and an [[Effective sequence length far above the alphabet size|effective length]] $T_{\mathrm{eff}}$ far above the alphabet size $q$. Take [[Two attention layers reduced to a position matrix and a token matrix|two attention layers]] with any position matrix $A^{(1)}$ and with the token matrix $A^{(2)}=\beta_0I_q$, where $0<\beta_0\le c\,T_{\mathrm{eff}}^{-3/2}$. For a pair of positions $j\le i$ let

$$g_{ij}=\mathbb E_P\left[\sum_{s,s'}\frac{P_{ss'}}{\mu_P(s')}\,\mathbb P\left(z_j=s,\,z_i=s'\mid P\right)\right]-1 .$$

For the population loss $\mathcal L$, the [[Cross-entropy with a small constant added to the predicted probabilities|cross-entropy with a small constant]] $\varepsilon=T_{\mathrm{eff}}^{-1/2}$,

$$-\frac{\partial\mathcal L}{\partial A^{(1)}_{ij}}=\frac{\beta_0}{qT}\,a_{ij}\left(g_{ij}-\sum_{j'\le i}a_{ij'}g_{ij'}+O\!\left(T_{\mathrm{eff}}^{-1/2}\right)\right).$$

If position $i$ has a parent $\operatorname{pa}(i)$, then $g_{i,\operatorname{pa}(i)}\ge g_{ij}+\gamma^3/(2q)$ for every other $j\le i$, and $g_{i,\operatorname{pa}(i)}$ is the mean over $P$ of the [[Chi-squared divergence|chi-squared divergence]] of the joint law of $z_i$ and $z_{\operatorname{pa}(i)}$ from the product of their laws. If position $i$ has no parent, then $g_{ij}=0$ for every $j$.

```quote
It turns out that this expression is exactly equal to the $\chi^{2}$-mutual information, $I_{\chi^{2}}$, between $s_{i}$ and $s_{p(i)}$ conditioned on $\pi$. [...] Therefore $g_{i,j}$ is maximized at $j=p(i)$, and the gradient is aligned with the adjacency matrix of the causal graph $\mathcal{G}$.
```

> [!notation]
> - $T$ — the length of the input sequence.
> - $q$ — the number of symbols in the alphabet.
> - $P$ — the transition matrix of the sequence: $P_{ss'}$ is the probability of the symbol $s'$ after the symbol $s$.
> - $z_i$ — the token at position $i$.
> - $a_{ij}$ — the weight with which position $i$ attends to position $j$ in the first layer.
> - $s$ — a symbol of the alphabet; $s'$ is a second one.
> - $\mu_P$ — the stationary distribution of the chain with transition matrix $P$.
> - $g_{ij}$ — how strongly the gradient favours that position $i$ attends to position $j$.
> - $c$ — a positive constant that depends on $\gamma$ and $q$.
> - $\beta_0$ — the size of the token matrix.

## Proof

Lemma 3 and Appendix D.

- With a small token matrix, the second layer attends almost evenly. A long context makes the predicted probability of a symbol close to its stationary probability. This gives the formula for the gradient. The factor $a_{ij}$ and the subtracted mean come from the derivative of the softmax.
- For $j$ other than the parent, the Cauchy-Schwarz inequality bounds $g_{ij}$ by the average of two numbers. One is the chi-squared dependence of $z_i$ on its parent. The other is the dependence of $z_i$ on $z_j$.
- Given $P$, the token $z_j$ influences $z_i$ only through the parent. Dependence cannot grow along such a chain. This is the [[Data processing inequality|data processing inequality]], here for the chi-squared divergence. So the second number is the smaller one, and the prior condition makes the gap at least $\gamma^3/(2q)$.

## Remarks

- **A statement about a gradient at given weights.** The position matrix is arbitrary and the token matrix is the one of the first stage of training. From a zero position matrix, the entry of the parent takes the lead at the first step and keeps it. That is how the lemma is used in [[Layerwise training writes a latent causal tree into the first attention layer]].
- **What sets the speed.** The advantage of the parent is a dependence between tokens under the data: how much more often than chance a symbol follows its parent symbol, averaged over the prior. If the next token hardly depends on the previous one, the previous-token step has almost no gradient.
- The dependence is computed for each transition matrix first, and the mean over matrices is taken afterwards. So the parent is found although the rule differs from sequence to sequence.
