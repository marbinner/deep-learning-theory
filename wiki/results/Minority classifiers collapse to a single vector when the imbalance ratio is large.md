---
type: result
summary: In the layer-peeled model with cross-entropy, the classifiers of the minority classes coincide in the limit of an infinite imbalance ratio.
rigor: proved
kind: theorem
provenance: published
source: "[[fang2021exploring]]"
locator: "Theorem 5"
assumes: ["[[Layer-peeled model]]", "[[Feature dimension at least the number of classes]]"]
review: draft
---

Consider the [[Layer-peeled model|layer-peeled model]] with the cross-entropy loss and a training set in which $K_{\mathrm{A}}$ classes have $n_{\mathrm{A}}$ examples each and the remaining classes have $n_{\mathrm{B}}$ examples each, with $n_{\mathrm{A}} > n_{\mathrm{B}}$. Let

$$\rho = \frac{n_{\mathrm{A}}}{n_{\mathrm{B}}}$$

be the imbalance ratio, and call the classes with fewer examples the minority classes. Assume the feature dimension is at least the number of classes. Let $\left(W^{(L)\star}, \{h^\star_{i,c}\}\right)$ be any global minimizer of the model. As $\rho \to \infty$, with the numbers of classes in the two groups fixed, the classifier rows of any two minority classes coincide:

$$w^\star_c - w^\star_{c'} \to 0 \qquad \text{for all pairs } c \ne c' \text{ of minority classes}.$$

```quote
Assume $p\geq K$ and $n_{A}/n_{B}\to\infty$, and fix $K_{A}$ and $K_{B}$. Let $\left(\mathbf{H}^{\star},\mathbf{W}^{\star}\right)$ be any global minimizer of the Layer-Peeled Model (7) with the cross-entropy loss. As $R\equiv n_{A}/n_{B}\to\infty$, we have

$$\lim\mathbf{w}^{\star}_{k}-\mathbf{w}^{\star}_{{k^{\prime}}}=\bm{0}_{p},~\text{ for all }K_{A}<k<{k^{\prime}}\leq K.$$
```

> [!notation]
> - $\rho$ — the imbalance ratio $n_{\mathrm{A}}/n_{\mathrm{B}}$.
> - $w^\star_c$ — row $c$ of the optimal classifier $W^{(L)\star}$.

## Proof

The proof is by contradiction: the source splits the risk into the majority and the minority parts, bounds each with the programs (67) and (68) through Lemma 5, and derives a contradiction between the limits (70) and (71). The paper's intuitive account, not part of the proof, is that as the imbalance grows the majority classes become the predominant part of the risk function, so that minimizing the objective emphasizes the majority classifiers and shrinks the between-minority-class angles to zero. Whether the rows become exactly equal at a finite imbalance ratio the paper leaves as a question for future work.

## Remarks

The conclusion is a limit as the imbalance ratio tends to infinity, not a statement about a fixed dataset. The same paper's numerical solution of the model shows a finite threshold: the average cosine between minority classifiers reaches one once the ratio passes a value that depends on the class sizes and the norm bounds. The phenomenon is named *minority collapse*.
