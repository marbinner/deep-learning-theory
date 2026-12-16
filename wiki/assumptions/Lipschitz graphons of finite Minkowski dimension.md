---
type: assumption
summary: Each class's metric-measure space has finite Minkowski dimension and diameter at most one, its kernel is Lipschitz in each argument with uniformly positive degree, and its signal is Lipschitz.
axis: data
source: "[[maskey2022generalization]]"
locator: "Section 3, Eqs. (7)--(8)"
review: draft
---

For each class $j$, the metric-measure space $(\chi^j,\delta_{\chi^j},\mu^j)$ of the [[Random graph model]] has finite Minkowski dimension $D_{\chi^j}$: there are constants $C_{\chi^j},D_{\chi^j}>0$ such that its covering number satisfies

$$\mathcal{C}(\chi^j,\varepsilon,\delta_{\chi^j})\le C_{\chi^j}\,\varepsilon^{-D_{\chi^j}}$$

for every $\varepsilon>0$. The diameter of $\chi^j$ is at most one. The kernel $\omega^j$ of the model is Lipschitz in each argument with constant $\beta_{\omega^j}$, its kernel degree

$$\kappa_{\omega^j}(z)=\int_{\chi^j} \omega^j(z,z')\,\mathrm{d}\mu^j(z')$$

satisfies $\kappa_{\omega^j}(z)\ge\kappa_{\min}>0$ for all $z$, and the signal $s^j$ is Lipschitz with constant $\beta_{s^j}$. Let $D_\chi=\max_j D_{\chi^j}$ and $C_\chi=\max_j C_{\chi^j}$.

```quote
For every $j=1,\ldots,\Gamma$, we make the following assumptions, which hold for the remainder of the paper. We assume that there exist constants $C_{\chi^{j}},D_{\chi^{j}}>0$ such that

(7)

$$\mathcal{C}(\chi^{j},\varepsilon,d)\ \leq\ C_{\chi^{j}}\ \varepsilon^{-D_{\chi^{j}}}$$

for every $\varepsilon>0$. Denote $D_{\chi}=\max_{j}D_{\chi^{j}}$ and $C_{\chi}=\max_{j}C_{\chi^{j}}$ Such constants exist for every metric space with finite Minkowski dimension (see Appendix A). We assume that ${\rm diam}(\chi^{j}):=\sup_{x,y\in\chi^{j}}\{d(x,y)\}\leq 1$.
Further, we only consider kernels $W^{j}$ such that there exists a constant $\mathrm{d}_{\mathrm{min}}>0$ satisfying

(8)

$${\rm d}_{W^{j}}(x)\geq\mathrm{d}_{\mathrm{min}},$$

where the kernel degree ${\rm d}_{W^{j}}$ is defined in (4).
We moreover assume that $W^{j}(x,\cdot)$ and $W^{j}(\cdot,x)$ are Lipschitz continuous (with respect to its second and first variable, respectively) with Lipschitz constant $L_{W^{j}}$ for every $x\in\chi$. We also assume that the metric-space signal $f^{j}:\chi\to\mathbb{R}^{F}$ is Lipschitz continuous. Since the diameter of $\chi^{j}$ is finite, this means that $f^{j}\in L^{\infty}(\chi)$.
```

> [!notation]
> - $\chi^j$ — the set of points of the metric-measure space.
> - $\delta_{\chi^j}$ — the metric on $\chi^j$, written in the source as `$d$`.
> - $\mu^j$ — the probability measure on $\chi^j$.
> - $\omega^j$, $s^j$ — the kernel and signal of class $j$; the source writes them `$W^j$` and `$f^j$`.
> - $\mathcal{C}(\chi^j,\varepsilon,\delta_{\chi^j})$ — the $\varepsilon$-covering number of the metric space $\chi^j$.
> - $C_{\chi^j}$ — the covering-number constant of class $j$; $C_\chi$ is the maximum of $C_{\chi^j}$ over the classes.
> - $D_{\chi^j}$ — the Minkowski dimension of class $j$; $D_\chi$ is the maximum of $D_{\chi^j}$ over the classes.
> - $\beta_{\omega^j}$ — the Lipschitz constant of the kernel $\omega^j$ in each argument, and $\beta_{s^j}$ the Lipschitz constant of the signal $s^j$; the source writes them `$L_{W^j}$` and `$L_{f^j}$`.
> - $\kappa_{\omega^j}(z)$ — the kernel degree of $\omega^j$ at $z$; the source writes it `${\rm d}_{W^{j}}(x)$`.
> - $\kappa_{\min}$ — the uniform positive lower bound on the kernel degree; the source writes it `$\mathrm{d}_{\mathrm{min}}$`.
> - $\varepsilon$ — a radius in the covering-number definition.
> - $z$ — a point of a class's metric space; $z'$ is a second point.

## Remarks

The source writes the metric `$d$`, the kernel `W`, the signal `f` and the kernel degree `${\rm d}_{W^j}$`; this note renames them to $\delta_\chi$, $\omega$, $s$ and $\kappa_\omega$ because $d$, $W$ and $f$ already have meanings in the wiki. The positive lower bound on the kernel degree keeps the continuous mean aggregation well defined; the finite Minkowski dimension and the Lipschitz regularity control the covering of the metric space in the convergence argument.
