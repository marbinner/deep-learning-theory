---
type: assumption
summary: The input vectors of a tensor program are independent Gaussian draws, the same distribution for every coordinate of a class of vectors of one dimension.
axis: data
source: "[[yang2019tensor]]"
locator: "Assumption F.3"
review: draft
---

The input G-vars of a tensor program are sampled, not computed. For each common dimension class $\mathcal{C}$ of dimension $m$, and for each coordinate $\alpha \in [m]$, the vector of all input G-vars in $\mathcal{C}$ at coordinate $\alpha$ is an independent draw from one Gaussian distribution $\mathcal{N}(\nu^{\mathrm{in}}_{\mathcal{C}}, \Delta^{\mathrm{in}}_{\mathcal{C}})$, with a mean vector and a covariance matrix over the input G-vars of the class.

```quote
Suppose further for each CDC $\mathcal{C}$ with dimension $n$, for each $\alpha\in[n]$, we sample, i.i.d., $\{x_{\alpha}:x\in\mathcal{C}\text{ and }x\text{ is input G-var}\}\sim\mathcal{N}(\mu^{\mathcal{C}},\Sigma^{\mathcal{C}})$ for some mean $\mu^{\mathcal{C}}$ and covariance $\Sigma^{\mathcal{C}}$ over input G-vars in $\mathcal{C}$.
```

> [!notation]
> - $\mathcal{C}$ — a common dimension class: a set of vectors of the program that the rules force to have the same dimension.
> - $\nu^{\mathrm{in}}_{\mathcal{C}}$ — the mean vector of the input G-vars of the class $\mathcal{C}$.
> - $\Delta^{\mathrm{in}}_{\mathcal{C}}$ — their covariance matrix.
> - $\alpha$ — the coordinate of a vector of the program.

## Remarks

- The class $\mathcal{C}$ is a set of vectors of the program that the rules force to have the same dimension: an input embedding and the pre-activations computed from it, for example.
- The source writes the mean and covariance as `\mu^{\mathcal{C}}` and `\Sigma^{\mathcal{C}}`; this note writes them $\nu^{\mathrm{in}}_{\mathcal{C}}$ and $\Delta^{\mathrm{in}}_{\mathcal{C}}$, because $\Sigma$ is the covariance of the inputs throughout the wiki.
- The condition is on the vectors the program starts from, not on the raw inputs of a network. In a network the input embedding $W x$ is such a vector, and it is Gaussian because $W$ is.
