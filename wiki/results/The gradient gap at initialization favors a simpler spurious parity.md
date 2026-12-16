---
type: result
summary: "At initialization of a two-layer ReLU network on Boolean spurious parity data, the population gradient gap is larger on spurious coordinates than on core coordinates when the spurious parity is simpler and the correlation is strong."
rigor: proved
kind: lemma
provenance: published
source: "[[qiu2024complexity]]"
locator: "Section 4, Lemma 1, and Appendix B.1.4, Lemma 1 (formal)"
assumes: ["[[Boolean spurious feature dataset]]", "[[Symmetric random-sign initialization for parity]]", "[[Doubled logistic loss]]", "[[Two-layer ReLU network with a bias and an unnormalized readout]]"]
uses: ["[[Two-layer ReLU network with a bias and an unnormalized readout]]"]
independent-of: [algorithm, regime]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Learning order from the data distribution]]"]
review: draft
---

Let the data be a [[Boolean spurious feature dataset]] whose core and spurious features are parities of even degrees $c$ and $s$ with $s \ll c$, and whose remaining $u = d - c - s$ coordinates are irrelevant, with $u$ odd. Train a [[Two-layer ReLU network with a bias and an unnormalized readout|two-layer ReLU network with a bias]] by [[Doubled logistic loss|doubled logistic loss]], initialized as in [[Symmetric random-sign initialization for parity]]. Let $\xi_k = \widehat{\mathsf{Maj}}([k])$ be the Fourier coefficient of the $d$-variable majority function on a set of $k$ coordinates. In the formal Lemma 1 of Appendix B.1.4 the coordinate gradients carry sign factors determined by the coordinates of the input weights $w_i$. For the informal Lemma 1 of Section 4 the source assumes the input weights $w_i$ are the all-ones vector; under that assumption, at initialization there is a set of neurons for which the population gradient gaps on the spurious and core coordinates, relative to the irrelevant coordinates, are

$$g_s = -\Bigl(\mathrm{q} - \frac12\Bigr)(\xi_{s-1} - \xi_{s+1}), \qquad g_c = -\frac12(\xi_{c-1} - \xi_{c+1}),$$

where $\mathrm{q}$ is the correlation strength. Since $|\xi_k| \asymp d^{-(k-1)/2}$ decreases with $k$, for strong correlation the gap on the simpler spurious parity is exponentially larger than the gap on the more complex core parity when the complexity gap $c - s$ is large.

```quote
###### Lemma 1 (informal).

Let $\xi_{k}=\widehat{\mathsf{Maj}}([k])$ be the $k$-th Fourier coefficient of the $n=c+s+u$ variable Majority function. At initialization, there is a set of neurons such that the population gradient gap on the variables compared to the irrelevant variables66 6 These quantities are negative because they refer to the gradient and when we update the weights using gradient descent, the sign will cancel to have a positive contribution on the weights. are:

1.

Spurious Variable: $-(\lambda-\frac{1}{2})(\xi_{s-1}-\xi_{s+1})$,

2.

Core Variable: $-\frac{1}{2}(\xi_{c-1}-\xi_{c+1})$.

We know that $|\xi_{k}|\approx\Theta\left(n^{-(k-1)/2}\right)$ is monotonically decreasing with $k$, and thus we see the population gradient gap is exponentially higher for the spurious feature than the core feature with respect to the difference in complexity $c-s$ when $\lambda$ is large[...]
```

> [!notation]
> - $\xi_k$ — the Fourier coefficient $\widehat{\mathsf{Maj}}([k])$ of the $d$-variable majority function on a set of $k$ coordinates.
> - $\widehat{\mathsf{Maj}}$ — the Fourier coefficient of the majority function on the Boolean hypercube.
> - $g$ — the population gradient gap at initialization relative to the irrelevant coordinates; $g_s$ is its value on spurious coordinates and $g_c$ on core coordinates.
> - $\mathrm{q}$ — the correlation strength, the source's `\lambda`; it is written $\mathrm{q}$ because $\lambda$ is the penalty strength in this wiki.

## Proof

In [[qiu2024complexity]], Appendix B.1.4, with the all-ones input weights assumed there for the informal statement. The source computes the population gradient of the doubled logistic loss at initialization by splitting the data distribution into its uniform component and its label-aligned component and expressing both through Fourier coefficients of the majority function. The formal lemma keeps the sign factors in the coordinate gradients; the difference between the spurious or core coordinate gradient and the irrelevant coordinate gradient reduces to the expressions above under the all-ones assumption. The bound on $|\xi_k|$ is the Fourier concentration of the majority function.

## Remarks

- The source writes its total input dimension as `n = c + s + u`; this note writes $d$ because $n$ is the sample size in this wiki.
- The source calls the lemma informal in Section 4 and proves the coordinate-wise gradient formulas with sign factors in Appendix B.1.4 as Lemma 1 (formal). The expressions above are the gaps that the source reports in the informal statement under the all-ones input-weight assumption.
- The bounds are not an end-to-end learning theorem: the source combines the gap with layer-wise training in its Theorem 1 (informal), and leaves the general end-to-end spurious-parity dynamics open (Section 4).
- The result is about the population gradient at initialization; the informal gap formulas use the source's all-ones input-weight assumption, and the formal lemma keeps the sign factors of the mirrored random-sign initialization, which makes the network output zero at every input. It does not cover a general random initialization or a nonlinear feature that is not a parity.
