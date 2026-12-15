---
type: assumption
summary: The normalized expected Moreau envelopes of the loss and regularizer converge in probability to continuous summary functions, with a residual-growth or subgradient-bound condition.
axis: objective
source: "[[thrampoulidis2016precise]]"
locator: "Assumption 1"
review: draft
---

Let $\mathcal{E}$ and $r$ be the convex loss and regularizer of the [[Convex loss and convex regularizer|regularized M-estimator]], and let $e_{\mathcal{E}}$ and $e_r$ be their Moreau envelopes:

$$e_{\mathcal{E}}(v;\tau)=\min_{q\in\mathbb{R}^{n}}\left\{\frac{1}{2\tau}\lVert v-q\rVert^{2}+\mathcal{E}(q)\right\}, \qquad e_r(u;\tau)=\min_{q\in\mathbb{R}^{p}}\left\{\frac{1}{2\tau}\lVert u-q\rVert^{2}+r(q)\right\}.$$

For every $c\in\mathbb{R}$ and $\tau>0$ there exist continuous functions $\Lambda:\mathbb{R}\times\mathbb{R}_{>0}\to\mathbb{R}$ and $F:\mathbb{R}\times\mathbb{R}_{>0}\to\mathbb{R}$ such that

$$\frac{1}{n}\left\{e_{\mathcal{E}}(c g+z;\tau)-\mathcal{E}(z)\right\} \xrightarrow{\mathbb{P}} \Lambda(c,\tau), \qquad \frac{1}{p}\left\{e_r(c h+\theta^\star;\tau)-r(\theta^\star)\right\} \xrightarrow{\mathbb{P}} F(c,\tau),$$

where $g\in\mathbb{R}^{n}$ and $h\in\mathbb{R}^{p}$ are independent standard Gaussian vectors independent of the signal $\theta^\star$ and the noise $z$. At least one of the following holds: there is a constant $C>0$ with $\lVert z\rVert/\sqrt{n}\le C$ with probability approaching one, or $\sup_{v\in\mathbb{R}^{n}}\sup_{s\in\partial\mathcal{E}(v)}\lVert s\rVert<\infty$ for every $n$.

```quote
Assumption 1 (Summary functionals $L$ and $F$). We say that Assumption 1 holds if: (a) For all $c\in\mathbb{R}$ and $\tau>0$, there exist continuous functions $L:\mathbb{R}\times\mathbb{R}_{>0}\rightarrow\mathbb{R}$ and $F:\mathbb{R}\times\mathbb{R}_{>0}\rightarrow\mathbb{R}$ such that55 5 The convergence above is in probability over $\mathbf{z}\sim p_{\mathbf{z}},\mathbf{x}_{0}\sim p_{\mathbf{x}_{0}},\mathbf{g}\sim\mathcal{N}(0,\mathbf{I}_{m})$ and $\mathbf{h}\sim\mathcal{N}(0,\mathbf{I}_{n})$. $\frac{1}{m}\left\{\mathrm{e}_{{\mathcal{L}}}\left({c\mathbf{g}+\mathbf{z}};{\tau}\right)-\mathcal{L}(\mathbf{z})\right\}\xrightarrow{P}L\left({c},{\tau}\right)\qquad\text{ and }\qquad\frac{1}{n}\left\{\mathrm{e}_{{f}}\left({c\mathbf{h}+\mathbf{x}_{0}};{{\tau}}\right)-f(\mathbf{x}_{0})\right\}\xrightarrow{P}F\left({c},{\tau}\right),$ (b) At least one of the following holds. There exists constant $C>0$ such that $\frac{\|\mathbf{z}\|_{2}}{\sqrt{m}}\leq C$ with probability approaching 1 (w.p.a.1), or, $\sup_{\mathbf{v}\in\mathbb{R}^{m}}\sup_{\mathbf{s}\in\partial\mathcal{L}(\mathbf{v})}\|\mathbf{s}\|_{2}<\infty$ for all $m\in\mathbb{N}$.
```

> [!notation]
> - $e_{\mathcal{E}}$ — the Moreau envelope of the loss; the same symbol with subscript `r` is the envelope of the regularizer.
> - $\Lambda$ — the continuous summary function of the loss, on $\mathbb{R}\times\mathbb{R}_{>0}$.
> - $F$ — the continuous summary function of the regularizer, on $\mathbb{R}\times\mathbb{R}_{>0}$.
> - $c$ — the scalar amplitude of the Gaussian perturbation in the envelope.
> - $\tau$ — the parameter of the Moreau envelope.
> - $g$, $h$ — independent standard Gaussian vectors in $\mathbb{R}^{n}$ and $\mathbb{R}^{p}$.
> - $q$ — the minimization variable in the definition of a Moreau envelope.
> - $u$ — a parameter vector in $\mathbb{R}^{p}$ at which the regularizer's envelope is evaluated.

## Remarks

- The source writes its loss as `\mathcal{L}` and its regularizer as `f`, and its dimensions as `m` for measurements and `n` for the signal; this note uses $\mathcal{E}$, $r$, $n$ and $p$.
- This note keeps part (a) and the growth condition in part (b) of the source's Assumption 1. Theorem 3.1 of the source also requires its Assumption 2, a set of continuity and growth properties of the two functionals, including $\lim_{\tau\to 0^+}F(\tau,\tau)=0$ and a condition involving the limit of $\mathcal{E}(z)/n$. Those are stated with the theorem in the statement note that uses them.
