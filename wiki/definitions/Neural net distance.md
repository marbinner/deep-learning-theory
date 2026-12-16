---
type: definition
kind: quantity
summary: The supremum over a class of neural networks of the absolute difference between their expected outputs under two distributions, the integral probability metric that GAN training optimizes when the discriminator is a network.
source: "[[zhang2017discrimination]]"
locator: "Section 1, Eq. (1) and Section 3.1, Eq. (10)"
review: draft
---

For a class $\mathcal{F}$ of functions on the input space and two distributions $\mu$ and $\nu$, the **integral probability metric** of the class is

$$d_{\mathcal{F}}(\mu,\nu) = \sup_{f\in\mathcal{F}} \left\lvert \mathbb{E}_{x\sim\mu}[f(x)] - \mathbb{E}_{x\sim\nu}[f(x)] \right\rvert .$$

When $\mathcal{F}$ is a class of neural networks, $d_{\mathcal{F}}$ is called the **neural net distance**; when the class is parametrized by $p$ parameters, the source writes it $\mathcal{F}_{nn}$. The same quantity for a class of functions to $[0,1]$ and measuring function the identity is the special case $d_{\mathcal{F}}$ of [[F-divergence with a measuring function]].

```quote
Due to computational tractability, however, the practical GANs take $\mathcal{F}$ as a parametric function class, typically,
${\mathcal{F}}_{\text{nn}}=\{f_{\theta}(x)\colon\theta\in\Theta\}$ where $f_{\theta}(x)$ is a neural network indexed by parameters $\theta$ that take values in $\Theta\subset\mathbb{R}^{p}$.
Consequently, the related $d_{{\mathcal{F}}_{\text{nn}}}(\mu,\nu)$ is called neural network distance, or neural distance (Arora et al., 2017).
```

> [!notation]
> - $\mu$, $\nu$ — a probability distribution on $\mathbb{R}^d$.

## Remarks

- The source's discriminators are functions on the input space taking real values; in [[arora2017generalization]] the same special case is written for discriminators from the data space to $[0,1]$, and the output range there is a condition on that class.
- The formula with the absolute value agrees with the source's supremum over an even class: when $f \in \mathcal{F}$ implies $-f \in \mathcal{F}$, the supremum of the signed difference equals the supremum of its absolute value.
