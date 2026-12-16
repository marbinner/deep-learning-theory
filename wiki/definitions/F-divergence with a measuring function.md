---
type: definition
kind: quantity
summary: A divergence between two distributions defined by maximizing a concave measuring function of a discriminator's scores over a function class, containing the neural net distance when the measuring function is the identity.
source: "[[arora2017generalization]]"
locator: "Definition 2"
review: draft
---

Let $\mathcal{F}$ be a class of functions from $\mathbb{R}^d$ to $[0,1]$ such that $f \in \mathcal{F}$ implies $1-f \in \mathcal{F}$, and let $\psi$ be a concave measuring function on $[0,1]$. The **$\mathcal{F}$-divergence with measuring function $\psi$** between two distributions $\mu$ and $\nu$ supported on $\mathbb{R}^d$ is

$$d_{\mathcal{F},\psi}(\mu,\nu) = \sup_{D\in\mathcal{F}} \Bigl( \mathbb{E}_{x\sim\mu}\bigl[\psi(D(x))\bigr] + \mathbb{E}_{x\sim\nu}\bigl[\psi(1-D(x))\bigr] - 2\psi(1/2) \Bigr).$$

When $\psi(t)=t$, the divergence reduces to the symmetric integral probability metric

$$d_{\mathcal{F}}(\mu,\nu) = \sup_{D\in\mathcal{F}} \left\lvert \mathbb{E}_{x\sim\mu}[D(x)] - \mathbb{E}_{x\sim\nu}[D(x)] \right\rvert .$$

```quote
#### Definition 2 ($\mathcal{F}$-distance) .
Let $\mathcal{F}$ be a class of functions from $\mathbb{R}^{d}$ to $[0,1]$ such that if $f\in\mathcal{F},1-f\in\mathcal{F}$. Let $\phi$ be a concave measuring function. Then the $\mathcal{F}$-divergence with respect to $\phi$ between two distributions $\mu$ and $\nu$ supported on $\mathbb{R}^{d}$ is defined as
$\displaystyle d_{\mathcal{F},\phi}(\mu,\nu)=$
$\displaystyle\sup_{D\in\mathcal{F}}\E_{x\sim\mu}[\phi(D(x))]+\E_{x\sim\nu}[\phi(1-D(x))]-2\phi(1/2)$
[...]
Technically it is a pseudometric. This is also known as integral probability metrics(Müller, 1997). , and with slightly abuse of notation we write it simply as $d_{\mathcal{F}}(\mu,\nu)=\sup_{D\in\mathcal{F}}\left|\E_{x\sim\mu}[D(x)]-\E_{x\sim\nu}[D(x)]\right|.$
```

> [!notation]
> - $\mu$, $\nu$ — a probability distribution on $\mathbb{R}^d$.
> - $D$ — a discriminator in the class $\mathcal{F}$.
> - $\psi$ — the concave measuring function on $[0,1]$ of the F-divergence.

## Remarks

- The source writes the measuring function as `\phi`; this wiki writes it $\psi$, because $\varphi$ is the activation function and the spelling `\phi` is not used. The source writes the distributions as $\mu$ and $\nu$, which are kept.
- The divergence is defined for distributions supported on $\mathbb{R}^d$; the class $\mathcal{F}$ is closed under complement so that swapping the two distributions does not change the value.
- When the discriminator class is taken from a family of neural networks and $\psi$ is the identity, the divergence is the [[Neural net distance]].
