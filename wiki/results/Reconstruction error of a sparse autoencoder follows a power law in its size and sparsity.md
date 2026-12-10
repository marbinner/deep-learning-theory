---
type: result
summary: For sparse autoencoders on GPT-4 residual streams, the normalized reconstruction error follows a joint power law in the number of latents and the number of active latents.
rigor: empirical
provenance: published
source: "[[gao2024scaling]]"
locator: "Section 3.1.4"
assumes: ["[[Sparse autoencoder]]", "[[Tied initialization of a sparse autoencoder]]", "[[Next-token prediction on text]]", "[[Causal language modeling on natural text]]"]
quantity: ["[[Normalized reconstruction error]]"]
architectures: ["[[Transformers]]"]
unreported: [data]
about: ["[[Sparse autoencoders]]"]
review: draft
---

For sparse autoencoders trained on the residual stream of GPT-4 models, the normalized reconstruction error $\mathrm{MSE}$ at convergence follows the joint power law

$$\mathrm{MSE}(m,k) = \exp\bigl(\alpha + \beta \log k + \delta \log m + \gamma \log k \log m\bigr) + \exp\bigl(\zeta + \omega \log k\bigr) ,$$

in the number $m$ of latents and the number $k$ of active latents, with fitted constants $\alpha = -0.50$, $\beta = 0.26$, $\delta = -0.017$, $\gamma = -0.042$, $\zeta = -1.32$ and $\omega = -0.085$. The law holds for small $k$, since reconstruction becomes trivial as $k$ approaches the dimension $d$ of the residual stream. The negative $\gamma$ makes the error fall faster in $m$ as $k$ grows, and the negative $\omega$ makes the irreducible part of the error fall as $k$ grows. The paper also reports that larger subject models require more latents for the same error at a fixed $k$.

```quote
We find that MSE follows a joint scaling law along the number of latents $n$ and the sparsity level $k$ (Figure 1b). Because reconstruction becomes trivial as $k$ approaches $d_{model}$,
this scaling law only holds for the small $k$ regime.
Our joint scaling law fit on GPT-4 autoencoders is:

$\displaystyle L(n,k)=\exp(\alpha+\beta_{k}\log(k)+\beta_{n}\log(n)+\gamma\log(k)\log(n))+\exp(\zeta+\eta\log(k))$

(3)

with $\alpha=-0.50$, $\beta_{k}=0.26$, $\beta_{n}=-0.017$, $\gamma=-0.042$, $\zeta=-1.32$, and $\eta=-0.085$.
```

> [!notation]
> - $\mathrm{MSE}$ — the normalized reconstruction error of a sparse autoencoder.
> - $\alpha$ — the constant term of the scaling law.
> - $\beta$ — the coefficient of the logarithm of the number of active latents.
> - $\delta$ — the coefficient of the logarithm of the number of latents.
> - $\gamma$ — the coefficient of the product of the two logarithms.
> - $\zeta$ — the constant of the irreducible term of the error.
> - $\omega$ — the exponent of the number of active latents in the irreducible term.

## Method

The autoencoders are trained on the residual stream at a layer five sixths of the way into the GPT-4 family models, with a context length of 64 tokens, and the inputs are normalized to unit norm after subtracting their mean. The fit is over GPT-4 autoencoders at many numbers of latents and several sparsity levels; the paper fits the joint form to the measured errors and reports the constants above. The error is the normalized reconstruction error of [[Normalized reconstruction error]], and $k$ is the number of active latents of the TopK activation.

## Remarks

The source writes the number of latents as `n`, the normalized reconstruction error as `L`, the coefficient of the latents as `\beta_n`, and the coefficient of the sparsity as `\beta_k`; this note writes $m$, $\mathrm{MSE}$, $\delta$ and $\beta$, since $n$ is the number of training examples in the wiki and $L$ is the depth, and two coefficients indexed by the same letter would be one symbol. The paper's other fit, written `L(C)`, is the error at an optimal allocation of a fixed compute budget; the law above is the one fitted to convergence. The paper does not report on what text the activations were collected.