---
type: definition
kind: object
summary: The set of probability distributions whose g-divergence from a reference distribution is at most a radius r.
source: "[[kuhn2025distributionally]]"
locator: "Section 2.2, Definition 2.5 and Equation (16)"
axis: objective
review: draft
---

Let $g:\mathbb{R}\to(-\infty,\infty]$ be a lower semicontinuous convex entropy function with $g(1)=0$ and $g(u)=+\infty$ for $u<0$. For probability distributions $Q$ and $P$ on $\mathcal{X}$ with $Q\ll P$, the **$g$-divergence** (also called a phi-divergence) of $Q$ from $P$ is

$$D_g(Q\Vert P)=\int_{\mathcal{X}} g\!\left(\frac{\mathrm{d}Q}{\mathrm{d}P}(x)\right)\mathrm{d}P(x),$$

with the perspective convention of the source when $Q$ is not absolutely continuous with respect to $P$. For a reference distribution $P$ on $\mathcal{X}$ and a radius $r\ge0$, the **phi-divergence ambiguity set** in the restricted form of the source is

$$\mathcal{Q}=\{Q\in\mathcal{P}(\mathcal{X}):Q\ll P,\ D_g(Q\Vert P)\le r\},$$

where $\mathcal{P}(\mathcal{X})$ is the set of all Borel probability distributions on $\mathcal{X}$.

```quote
#### Definition 2.5 ($\phi$-Divergences ( Csiszár 1963 , Csiszár 1967 , Ali and Silvey 1966 ) ) .

The (generalized) $\phi$-divergence of ${\mathbb{P}}\in{\mathcal{P}}({\mathcal{Z}})$ with respect to $\hat{{\mathbb{P}}}\in{\mathcal{P}}({\mathcal{Z}})$ is given by

$\displaystyle{\text{D}}_{\phi}({\mathbb{P}},\hat{{\mathbb{P}}})=\int_{{\mathcal{Z}}}\phi^{\pi}\left(\frac{\mathrm{d}{\mathbb{P}}}{\mathrm{d}\rho}(z),\frac{\mathrm{d}\hat{{\mathbb{P}}}}{\mathrm{d}\rho}(z)\right)\mathrm{d}\rho(z),$

where $\phi$ is an entropy function and $\rho\in{\mathcal{M}}_{+}({\mathcal{Z}})$ is any dominating measure. This means that ${\mathbb{P}}$ and $\hat{\mathbb{P}}$ are absolutely continuous with respect to $\rho$, that is, ${\mathbb{P}},\hat{{\mathbb{P}}}\ll\rho$.
[...]
The DRO literature often focuses on the restricted $\phi$-divergence ambiguity set

$\displaystyle{\mathcal{P}}=\left\{{\mathbb{P}}\in{\mathcal{P}}({\mathcal{Z}})\,:\,{\mathbb{P}}\ll\hat{\mathbb{P}},\penalty\ {\text{D}}_{\phi}({\mathbb{P}},\hat{\mathbb{P}})\leq r\right\}$

(16)
```

> [!notation]
> - $P$ — a probability distribution on the data space.
> - $Q$ — a probability distribution on the data space.
> - $g$ — the convex entropy function defining the divergence; the source writes it `\phi`.
> - $u$ — the argument of the entropy function, a density ratio.
> - $D_g(Q\Vert P)$ — the g-divergence of $Q$ from $P$.
> - $r$ — the radius of the ambiguity set.
> - $\mathcal{Q}$ — the ambiguity set: the family of distributions under which the worst-case risk is taken.
> - $\mathcal{P}(\mathcal{X})$ — the set of all Borel probability distributions on $\mathcal{X}$.

## Remarks

- The source writes the entropy function as `\phi` and calls the divergence a phi-divergence; this note writes $g$ for the convex function, following [[f-divergence]], because $\varphi$ is reserved for the activation function throughout the wiki. The page name keeps the usual name of the ambiguity set.
- The source's generalized divergence uses a perspective in a dominating measure, which allows finite values for pairs of distributions that are not absolutely continuous. Its Equation (15) is the unrestricted phi-divergence ambiguity set; the restricted set in Equation (16) adds $Q\ll P$. This note states the restricted form (16), which is the one used in the variance-regularization theorem of [[kuhn2025distributionally]].
- The set is a condition on the `objective` part of a setup: a result about a DRO problem over such a set holds under this definition with the parameter $r$ and the convex function $g$ fixed. The Cressie-Read divergences are a one-parameter family of $g$-divergences; see [[Cressie-Read divergence]].
