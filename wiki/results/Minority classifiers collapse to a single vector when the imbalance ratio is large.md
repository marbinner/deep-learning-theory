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

Consider the [[Layer-peeled model|layer-peeled model]] with the cross-entropy loss and a training set in which some classes have $N_1$ examples each and the remaining classes have $N_2$ examples each, with $N_1 > N_2$. Let

$$\rho = \frac{N_1}{N_2}$$

be the imbalance ratio, and call the classes with fewer examples the minority classes. Assume the feature dimension is at least the number of classes. Let $\left(W^{(L)\star}, \{h^\star_{i,c}\}\right)$ be any global minimizer of the model. As $\rho \to \infty$, with the numbers of classes in the two groups fixed, the classifier rows of any two minority classes coincide:

$$w^\star_c - w^\star_{c'} \to 0 \qquad \text{for all pairs } c \ne c' \text{ of minority classes}.$$

> [!notation]
> - $\rho$ — the imbalance ratio $N_1/N_2$.
> - $w^\star_c$ — row $c$ of the optimal classifier $W^{(L)\star}$.

## Proof

The source proves it in the SI Appendix by splitting the risk into the majority and minority parts, bounding each with programs (67) and (68) through Lemma 5, and deriving a contradiction between the limits (70) and (71). The argument shows that as the majority classes dominate the risk, the optimal minority classifiers are driven together; the paper notes that whether they become exactly equal at a finite ratio is left open.

## Remarks

The conclusion is a limit as the imbalance ratio tends to infinity, not a statement about a fixed dataset. The same paper's numerical solution of the model shows a finite threshold: the average cosine between minority classifiers reaches one once the ratio passes a value that depends on the class sizes and the norm bounds. The phenomenon is named *minority collapse*.
