---
type: assumption
title: "The weights satisfy a split spectral norm product bound"
summary: The split spectral norm product of the network, the product over the layers of the largest spectral norm of the weights on the coordinates that can be active at once, is at most a fixed budget G.
axis: architecture
source: "[[shi2026optimal]]"
locator: "Section 2.2, the definition of the class F_SSNN(D, W, G) after Eq. (3)"
review: draft
---

The network's [[Split spectral norm product]] is at most a fixed budget $G$:

$$\rho(f) \le G.$$

The source proves that the Lipschitz constant of the network in the Euclidean norm is at most its split spectral norm product, so every network that meets the bound is $G$-Lipschitz in the Euclidean norm: a perturbation of the input by $\eta_\star$ changes the output by at most $G\eta_\star$ everywhere. The bound is a bound on $\rho(f)$, not on the Lipschitz constant itself; the source states the two as $\mathrm{Lip}(f) \le \rho(f) \le G$, and says nothing that makes a network of Lipschitz constant exactly $G$. The source's class of networks of a given depth, of width at most a bound $\mathcal{W}_\star$ and split spectral norm product at most $G$ is the class of networks whose representation meets the bound ([[shi2026optimal]], Section 2.2).

```quote
For any $\mathcal{G}>0$, define the SSNP constrained neural network (SSNN) class by $\mathcal{F}_{\text{SSNN}}(\mathcal{D},\mathcal{W},\mathcal{G})=\big\{f_{\Theta}\in\mathcal{F}_{\text{FNN}}(\mathcal{D},\mathcal{W}):\rho(f_{\Theta})\leq\mathcal{G}\big\}.$
```

> [!notation]
> - $G$ — the budget on the split spectral norm product; the source writes it with a calligraphic G.
> - $\eta_\star$ — the radius of a perturbation of the input; the source writes it with the Greek letter eta.
> - $\mathcal{W}_\star$ — the bound on the width of the networks of the source's class; the source writes it with a calligraphic W.
> - $\rho(f)$ — the split spectral norm product of the network $f$.
> - $\mathrm{Lip}(f)$ — the Lipschitz constant of $f$, as in [[Lipschitz constant]].

## Remarks

- The condition restricts the architecture only: it bounds a quantity computed from the weights, and says nothing about the target, the data, the loss or how the weights are found.
- It is a bound on the Lipschitz constant through a computable product, weaker than [[Every layer of the network is nonexpansive]] when the budget is one — a nonexpansive network has split spectral norm product at most one, but a network with budget $G > 1$ need not have every layer nonexpansive — and it is a bound on the same quantity as [[The weights of a zero-padded convolutional network satisfy a product bound]] but with a different norm per layer: the spectral norm of the submatrix on the active coordinates, rather than the induced infinity norm of the weights and bias.
- The bound depends on the representation: the same function can be written with different split spectral norm products, so the condition is a condition on the weights, not on the function ([[shi2026optimal]], Section 2.2).