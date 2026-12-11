---
type: definition
kind: object
family: normalization
summary: A layer that divides each weight matrix by its largest singular value, so that the layer's Lipschitz constant is one.
axis: architecture
source: "[[miyato2018spectral]]"
locator: "Section 2.1, Eq. (8)"
normalizes-over: weights
centres: no
learned-scale: no
learned-shift: no
batch-statistics: no
review: draft
---

**Spectral normalization** divides the weight matrix $W$ of a layer by its largest singular value $\lVert W \rVert$,

$$\bar W = W / \lVert W \rVert,$$

so that the layer's spectral norm is one and it is 1-Lipschitz: it cannot stretch an input by more than one. The source estimates the largest singular value by one round of the power iteration at each update, keeping a random unit vector per weight and reusing the one of the previous update, and reports that after training the spectral norms of its layers float around $1$–$1.05$ ([[miyato2018spectral]], Section 2.2, Appendix A, Eq. (19), and Section 4.1.1). A network whose activations are each 1-Lipschitz and whose every weight matrix is normalized this way has a Lipschitz constant at most the product of the spectral norms of its layers, and with every layer normalized, at most $1$ ([[miyato2018spectral]], Section 2.1, Eqs. (6) to (8)). The source introduces it to control the Lipschitz constant of a [[Generative adversarial networks|generative adversarial network]]'s discriminator. It differs from [[Weight normalization]] in what it fixes: [[salimans2016weight]] write each weight vector as a learned gain times a unit vector, which fixes the Euclidean norm of each row and can push the matrix towards rank one, while spectral normalization scales only the largest singular value to one and leaves the rest of the spectrum free ([[miyato2018spectral]], Section 3).

```quote
Our spectral normalization normalizes the spectral norm of the weight matrix $W$ so that it satisfies the Lipschitz constraint $\sigma(W)=1$: [...] (8) If we normalize each $W^{l}$ using (8), we can appeal to the inequality (7) and the fact that $\sigma\left(\bar{W}_{\rm SN}(W)\right)=1$ to see that $\|f\|_{\rm Lip}$ is bounded from above by $1$.
```

> [!notation]
> - $\bar W$ — the weight matrix after spectral normalization, $W$ divided by its largest singular value.
> - $u$ — the random unit vector that the power iteration starts from, one kept per weight matrix, re-used at every update.
> - $\gamma$ — a learned scalar that multiplies the normalized weight matrix, in the reparametrization of the source's Appendix E.

## Remarks

- The source writes the normalization with the notation $\bar{W}_{\mathrm{SN}}(W) := W/\sigma(W)$, where $\sigma$ is the spectral norm; this wiki writes $\sigma$ for a standard deviation, so the note writes the largest singular value as $\lVert W \rVert$ ([[singular value decomposition (definition)]]). The source's Eq. (6) defines $\sigma(W)$ as the largest value of the norm of $W$ applied to an input of norm at most one: the operator norm of $W$, which equals its largest singular value.
- The layer is deterministic and computes the same map at training and at inference; it uses no statistic of the batch, subtracts no mean and learns no gain or shift. Its gradient through $W$ is $1/\lVert W \rVert$ times the identity minus the projection onto the first singular components ([[miyato2018spectral]], Section 2.3, Eqs. (9) and (10)); the source reads the second term as a data-dependent regularization of the first singular component and says it prevents the column space of $W$ from concentrating into one direction.
- In a convolutional layer the source evaluates the spectral norm of the kernel of four dimensions — output channels, input channels, kernel height, kernel width — on the two-dimensional matrix of as many rows as output channels and of as many columns as input channels times kernel height times kernel width, and notes that the spectral norm then depends on the size of the stride and the padding, though only by some predefined $K$ ([[miyato2018spectral]], Section 4, footnote 3).
- The source also splits the layer into the normalized weight matrix and a learned scalar, $W := \gamma \bar W_{\mathrm{SN}}$, a reparametrization that compromises the 1-Lipschitz constraint at that layer and, in their WGAN-GP experiments, improves the inception score on a regular CNN (Appendix E).