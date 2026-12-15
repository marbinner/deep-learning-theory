---
type: result
summary: A Gaussian matrix's primary min-max value has at most twice the auxiliary tail probability, and under convexity its minimizer's norm converges under a quadratic growth condition.
rigor: proved
kind: theorem
provenance: published
source: "[[thrampoulidis2014gaussian]]"
locator: "Theorem II.1"
assumes: ["[[Standard Gaussian comparison variables]]"]
independent-of: [target, architecture, initialization, algorithm, regime]
uses: ["[[Primary and auxiliary optimization problems]]"]
review: draft
---

Let $(G,g,h,\mathcal{S}_u,\mathcal{S}_v,\psi)$ define a [[Primary and auxiliary optimization problems|primary and auxiliary optimization]] with optimal values $\Phi(G)$ and $\Xi(g,h)$ and a minimizer $u_\Phi$ of the primary problem, under [[Standard Gaussian comparison variables]]. The following statements hold.

(i) For every size and every $c\in\mathbb{R}$,

$$\mathbb{P}\bigl(\Phi(G)<c\bigr)\le 2\,\mathbb{P}\bigl(\Xi(g,h)\le c\bigr).$$

(ii) If in addition the domains and coupling satisfy [[Compact convex domains with a convex-concave coupling]], then for every size, every $c\in\mathbb{R}$ and every $t>0$,

$$\mathbb{P}\bigl(|\Phi(G)-c|>t\bigr)\le 2\,\mathbb{P}\bigl(|\Xi(g,h)-c|\ge t\bigr).$$

(iii) Suppose the conditions of (ii) hold, let $\lVert\cdot\rVert$ be a norm on $\mathbb{R}^{p}$, and define

$$\chi(u;g,h)=\max_{v\in\mathcal{S}_v}\left\{\lVert u\rVert\, g^\top v+\lVert v\rVert\, h^\top u+\psi(u,v)\right\}.$$

If there exist deterministic numbers $d_\star$, $\alpha_\star$ and $\gamma>0$, independent of the size, such that

- $\Xi(g,h)\xrightarrow{\mathbb{P}} d_\star$,
- $\lVert u_\Xi(g,h)\rVert\xrightarrow{\mathbb{P}}\alpha_\star$ for a minimizer $u_\Xi(g,h)$ of the auxiliary problem,
- with probability one in the limit, $\chi(u;g,h)\ge \Xi(g,h)+\gamma\bigl(\lVert u\rVert-\lVert u_\Xi(g,h)\rVert\bigr)^2$ for every $u\in\mathcal{S}_u$,

then $\lVert u_\Phi(G)\rVert\xrightarrow{\mathbb{P}}\alpha_\star$.

```quote
Let $\{\mathbf{G}^{(n)},\mathbf{g}^{(n)},\mathbf{h}^{(n)},{\mathcal{S}}_{\mathbf{x}}^{(n)},{\mathcal{S}}_{\mathbf{y}}^{(n)},\psi^{(n)}(\cdot,\cdot)\}_{n\in\mathbb{N}}$ be a GMT admissible sequence as in Definition II.1, for which the entries of $\mathbf{G},\mathbf{h}$ and $\mathbf{g}$ are drawn i.i.d. $\mathcal{N}(0,1)$. Consider $\Phi^{(n)}(\mathbf{G})$ and $\phi^{(n)}(\mathbf{g},\mathbf{h})$ as in (14a) and (14b), and, $\mathbf{x}_{\Phi}^{(n)}(\mathbf{G})$ and $\mathbf{x}_{\phi}^{(n)}(\mathbf{g},\mathbf{h})$ optimal minimizers therein. The following three statements hold. (i) For any $n\in\mathbb{N}$ and $c\in\mathbb{R}$, $\displaystyle{\mathbb{P}}\left({\Phi}^{(n)}(\mathbf{G})<c\right)\leq 2{\mathbb{P}}\left({\phi}^{(n)}(\mathbf{g},\mathbf{h})\leq c\right).$ (16) (ii) If ${\mathcal{S}}_{\mathbf{x}}^{(n)}$, ${\mathcal{S}}_{\mathbf{y}}^{(n)}$ are convex and $\psi^{(n)}(\cdot,\cdot)$ is convex-concave on ${\mathcal{S}}_{\mathbf{x}}^{(n)}\times{\mathcal{S}}_{\mathbf{y}}^{(n)}$, then, for any $n\in\mathbb{N}$, $\mu\in\mathbb{R}$ and $t>0$: $\displaystyle{\mathbb{P}}\left(|{\Phi}^{(n)}(\mathbf{G})-\mu|>t\right)\leq 2{\mathbb{P}}\left(|{\phi}^{(n)}(\mathbf{g},\mathbf{h})-\mu|\geq t\right).$ (17) (iii) Assume the conditions of (ii) hold for all $n\in\mathbb{N}$. Let $\|\cdot\|$ denote some norm in $\mathbb{R}^{n}$ and recall (15). If, there exist deterministic values (independent of $m,n$) $d_{*},\alpha_{*}$ and $\tau>0$ such that (a) ${\phi}^{(n)}(\mathbf{g},\mathbf{h})\xrightarrow{P}d_{*}$, (b) $\|\mathbf{x}^{(n)}_{\phi}(\mathbf{g},\mathbf{h})\|\xrightarrow{P}\alpha_{*}$, (c) with probability 1 in the limit $n\rightarrow\infty$: $\{\upsilon^{(n)}(\mathbf{x};\mathbf{g},\mathbf{h})\geq{\phi}^{(n)}(\mathbf{g},\mathbf{h})+\tau(\|\mathbf{x}\|-\|\mathbf{x}^{(n)}_{\phi}(\mathbf{g},\mathbf{h})\|)^{2},~\forall\mathbf{x}\in{\mathcal{S}}_{\mathbf{x}}^{(n)}\}$, then, $\displaystyle\|\mathbf{x}^{(n)}_{\Phi}(\mathbf{G})\|\xrightarrow{P}\alpha_{*}.$ (18)
```

> [!notation]
> - $c$ — a real threshold in the tail comparison.
> - $\chi$ — the random function of the primary variable obtained by maximizing over the secondary variable in the auxiliary optimization.
> - $d_\star$ — the deterministic limit of the auxiliary optimal value.
> - $\alpha_\star$ — the deterministic limit of the norm of the auxiliary minimizer.
> - $\gamma$ — the positive constant of the quadratic growth condition in statement (iii).

## Proof

The source proves statements (i) and (ii) in Section II-C from Gordon's Gaussian min-max theorem, after comparing the two random processes by their Gaussian distributions. It proves statement (iii) in Appendix C: the two-sided tail bound and the quadratic growth condition localize any primary minimizer close to the auxiliary minimizer in norm, while the limits of the auxiliary value and norm force the primary norm to $\alpha_\star$.

## Remarks

- Statement (i) is one-sided and needs only the Gaussian variables and an admissible sequence; the two-sided comparison (ii) is where convexity of the domains and convex-concavity of $\psi$ enter. Statement (iii) also needs the auxiliary value to have a limit and the quadratic growth condition around the auxiliary minimizers.
- The source writes the primary domain and variable as `\mathcal{S}_{\mathbf{x}}` and `\mathbf{x}`, the row and column sizes as `m` and `n`, the auxiliary optimal value as `\phi`, and the auxiliary random function as `\upsilon`. This note writes them $\mathcal{S}_u$, $u$, $n$, $p$, $\Xi$ and $\chi$, to match the wiki's sizes and reserve $x$ for an input.
- The theorem gives convergence in probability of the norm of a primary minimizer, not a rate at which the primary and auxiliary values approach one another.
