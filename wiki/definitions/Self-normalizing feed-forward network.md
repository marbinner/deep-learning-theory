---
type: definition
kind: property
axis: architecture
summary: A feed-forward network whose activation maps the mean and the variance of a layer's activations to a fixed point, so that both stay near it across many layers.
source: "[[klambauer2017self]]"
locator: "Definition 1"
review: draft
---

Write $\mu$ and $\nu$ for the mean and the variance, across the units of one layer, of its activations, and $\tilde\mu$ and $\tilde\nu$ for the same two numbers in the layer above it. The **layer-to-layer map** $\chi$ of the moments takes the pair $(\mu, \nu)$ to the pair $(\tilde\mu, \tilde\nu)$ through one activation. A feed-forward network is **self-normalizing** if, for each activation of the network, it possesses a layer-to-layer map $\chi$ from a set $\mathcal{M}$ of pairs of moments into itself,

$$\chi(\mathcal{M}) \subseteq \mathcal{M}, \qquad \mathcal{M} = \bigl\{(\mu, \nu) : \mu \in [\mu_{\min}, \mu_{\max}],\ \nu \in [\nu_{\min}, \nu_{\max}]\bigr\},$$

with a stable and attracting fixed point that depends on the weight moments $\omega_{\mathrm{w}}$ and $\tau_{\mathrm{w}}$ of the network and lies in $\mathcal{M}$, and if every point of $\mathcal{M}$ converges to that fixed point when $\chi$ is applied again and again.

> [!notation]
> - $\mu$, $\nu$ — the mean and the variance, across the units of one layer, of its activations.
> - $\tilde\mu$, $\tilde\nu$ — the mean and the variance of the activations of the layer above it.
> - $\chi$ — the layer-to-layer map: it takes the mean and the variance of a layer's activations to those of the layer above.
> - $\mathcal{M}$ — the set of pairs of moments in which the activations stay, and into which $\chi$ maps them.
> - $\mu_{\min}$, $\mu_{\max}$, $\nu_{\min}$, $\nu_{\max}$ — the bounds that fix the set $\mathcal{M}$; the source's intervals are numbers of one paper and are not part of the definition.
> - $\omega_{\mathrm{w}}$, $\tau_{\mathrm{w}}$ — the sum of the weights of one unit and the sum of their squares.

```quote
A neural network is self-normalizing if it possesses a mapping
$g:\Omega\mapsto\Omega$ for each activation $y$ that maps mean and variance from one layer to the next
and has a stable and attracting fixed point depending on $(\omega,\tau)$ in $\Omega$.
Furthermore, the mean and the variance remain in the domain $\Omega$, that is $g(\Omega)\subseteq\Omega$, where
$\Omega=\{(\mu,\nu)\ |\ \mu\in[\mu_{\min},\mu_{\max}],\nu\in[\nu_{\min},\nu_{\max}]\}$.
When iteratively applying the mapping $g$, each point within $\Omega$ converges to this fixed point.
```

The source states the definition for each activation $y$ of the network separately, with its own weight moments, and requires the mean and the variance to remain in the domain that the definition names; here the domain is $\mathcal{M}$ and the map is $\chi$, since the symbols the source writes for them belong elsewhere in this wiki.

## Remarks

- The definition is about the propagation of the first two moments of the activations from one layer to the next, and it is a property of the activation together with the weight moments. It says nothing about the training loss and nothing about what training does to the weights.
- The moments are computed under two assumptions that the source states after the definition, in the section that derives the map: that the activations $x_i$ of the layer below are independent of one another and share the mean $\mu$ and the variance $\nu$, which makes the net input of a unit have mean $\mu\,\omega_{\mathrm{w}}$ and variance $\nu\,\tau_{\mathrm{w}}$; and that the net input is then approximately Gaussian by the central limit theorem, which is what makes the integrals of the map computable in closed form. The source says that the independence assumption is not fulfilled in general and elaborates on it later: the classical central limit theorem needs the variables to be independent and identically distributed, which typically does not hold for neural networks, but the Lyapunov central limit theorem does not require identical distribution and sums converge under weak dependence. Separately, the source says that the variance has much stronger influence than the mean on what the map does across layers.
- When the weight moments are the same for every unit of a layer the fixed point is the same for all of them; when they differ, the means and the variances are drawn into the intervals that $\mathcal{M}$ names.
- [[Self-normalizing network activation]] is one activation for which the source proves the property, under the conditions of its Theorem 1 on the weight moments.