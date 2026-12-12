---
type: result
summary: 'A modern Hopfield network with continuous states stores, with probability at least $1-\delta$, at least $\sqrt{\delta}\, c^{(d-1)/4}$ sufficiently separated random patterns on a sphere of radius $r\sqrt{d-1}$ in $\mathbb{R}^d$.'
rigor: proved
kind: theorem
provenance: published
source: "[[ramsauer2020hopfield]]"
locator: "Theorem 3 and Appendix A.1.6.1"
assumes: ["[[Continuous patterns on a sphere]]", "[[Stored patterns separated]]", "[[Modern Hopfield update]]"]
independent-of: [target, architecture, initialization, objective]
models: ["[[Hopfield network]]"]
review: draft
---

Let the $N$ stored patterns of a modern Hopfield network be drawn at random on the sphere of radius $M = r\sqrt{d-1}$ in $\mathbb{R}^d$, for a fixed $r$, and let the failure probability be $0 < \delta \le 1$. The patterns are required to satisfy the separation bound Eq. (300) of the source ([[Stored patterns separated]]), under which each pattern has a single fixed point in a sphere around it to which every point of the sphere converges. Define

$$a = \frac{2}{d-1}\bigl(1 + \log(2\beta r^2 \delta (d-1))\bigr), \qquad q = \frac{2 r^2 \beta}{5}, \qquad c = \frac{q}{W_0(\exp(a + \log q))},$$

where $W_0$ is the upper branch of the Lambert $W$ function, and require $c \ge \bigl(\frac{2}{\sqrt{\delta}}\bigr)^{4/(d-1)}$. Then with probability at least $1 - \delta$, the number of patterns the network stores satisfies

$$N \ge \sqrt{\delta}\; c^{\frac{d-1}{4}} .$$

The capacity grows exponentially in the dimension $d$ of the associative space; the source gives the concrete instances $c \ge 3.1546$ at $\beta = 1$, $r = 3$, $d = 20$, $\delta = 0.001$, and $c \ge 1.3718$ at $\beta = 1$, $r = 1$, $d = 75$, $\delta = 0.001$. The source writes the radius scale as `K`, the failure probability as `p` and the second auxiliary constant as `b`; this wiki writes them $r$, $\delta$ and $q$, because `K` is the kernel, `p` the number of parameters and `b` the bias vector throughout the wiki.

> [!notation]
> - $N$ — the number of stored patterns of the modern Hopfield network: the quantity the theorem bounds from below.
> - $r$ — the scale of the radius of the sphere on which the stored patterns are drawn: the radius is $M = r\sqrt{d-1}$, for a fixed $r$. The source writes `K`.
> - $\delta$ — the failure probability of the storage statement: the patterns are stored with probability at least $1 - \delta$, for a fixed $0 < \delta \le 1$. The source writes `p`.
> - $a$ — the auxiliary constant $a = \frac{2}{d-1}\bigl(1 + \log(2\beta r^2 \delta (d-1))\bigr)$ of the capacity bound.
> - $q$ — the auxiliary constant $q = \frac{2 r^2 \beta}{5}$ of the capacity bound. The source writes `b`.
> - $c$ — the constant $c = q / W_0(\exp(a + \log q))$ of the capacity bound, fixed by $\beta$, $r$ and $\delta$: the network stores at least $\sqrt{\delta}\, c^{(d-1)/4}$ patterns.
> - $\kappa$ — the constant $\kappa_{d-1} = \frac{1}{(d-1)\sqrt{\pi}}\, \frac{\Gamma(d/2)}{\Gamma((d-1)/2)}$ of the tail bound of Lemma A13; it bounds the probability that the minimal angle of $N$ random patterns on the sphere is small.
> - $\Gamma$ — the Gamma function, in the constant $\kappa_{d-1}$ of the tail bound of Lemma A13.
> - $W_0$ — the upper branch of the Lambert $W$ function, the inverse of $w \mapsto w \mathrm{e}^w$ on $w \ge -1$.

```quote
We assume a failure probability $0<p\leqslant 1$ and randomly chosen patterns on the sphere with radius $M:=K\sqrt{d-1}$. [...] and ensure $c\geq\left(\frac{2}{\sqrt{p}}\right)^{\frac{4}{d-1}}$. Then with probability $1-p$, the number of random patterns that can be stored is $N\ \geq\ \sqrt{p}\ c^{\frac{d-1}{4}}\ .$
```

## Proof

In [[ramsauer2020hopfield]], Theorem 3, proved in Appendix A.1.6.1 as Theorem A5: for random patterns on the sphere, the minimal angle has a tail bound (Lemma A13, under its hypothesis $\frac{\kappa_{d-1}}{2}\delta^{d-1} \le 1$); under the theorem's condition on $c$, the probability that the master inequality Eq. (311) — the separation condition for each pattern to have its own fixed point and basin — holds is at least $1-p$ (Eq. (336) of the source), and inverting it gives the lower bound $N \ge \sqrt{p}\,c^{(d-1)/4}$.

## Remarks

- The theorem is about the continuous modern Hopfield network of [[ramsauer2020hopfield]], whose patterns lie on a sphere; the binary case with exponential interaction is proven by [[demircigil2017model]] for the dynamics of Eq. (1) of that paper, with the number of patterns exponential in the number of neurons.
- The theorem bounds the number of patterns each with its own fixed point and basin, under the separation bound Eq. (300); it says nothing about retrieval from arbitrary states — the one-step retrieval with exponentially small error is [[The update rule of a modern Hopfield network retrieves a well separated stored pattern with one update and exponentially small error]], and the trade-off between separation and capacity is stated in Appendix A.1.6 of the source: small separation gives high capacity but slower convergence and higher error.
- The constant $c$ depends on $\beta$, $K$ and $p$ only through the expression above; the source discusses how the dimension of the associative space trades capacity against the size of the metastable states (Appendix A.6).