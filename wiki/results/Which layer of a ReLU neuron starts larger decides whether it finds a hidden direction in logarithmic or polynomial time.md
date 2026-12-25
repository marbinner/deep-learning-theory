---
type: result
summary: "For a ReLU neuron trained in both layers on a Hermite polynomial of a hidden direction, of even degree four or more, the larger layer decides whether the time to find it is logarithmic in the dimension or a power of it."
rigor: proved
kind: theorem
provenance: original
author: "Unpublished manuscript \"Seven laws of learning dynamics\"; proofs written out by Claude Opus 5.6"
date: "2026-12-25"
experiment: layer-balance-search-time
assumes: ["[[Isotropic Gaussian covariates]]", "[[Label whose mean depends on one hidden direction]]", "[[Rectified linear activation of a single neuron]]", "[[Bias-free single neuron]]", "[[Output weight of the right sign and a small positive overlap at the start]]", "[[Gradient flow on the population loss]]", "[[Squared loss]]"]
uses: ["[[Conserved quantity]]"]
about: ["[[Information exponent]]", "[[Balancedness and conservation laws]]", "[[Lazy and rich regimes]]", "[[Initialization schemes]]"]
models: ["[[Single-index models]]", "[[Learning a single neuron]]"]
independent-of: [regime]
review: draft
---

**Setting.** A neuron $f(x)=a\,\varphi(\langle w,x\rangle)$ with the ReLU $\varphi$ is trained on [[Isotropic Gaussian covariates|standard Gaussian inputs]] in $\mathbb{R}^d$. The [[Label whose mean depends on one hidden direction|mean of the label]] is $h_\kappa(\langle w^\star,x\rangle)$ with a unit vector $w^\star$ and the Hermite polynomial $h_\kappa$ of an even degree $\kappa\ge4$, normalized to $\mathbb{E}\,h_\kappa(z)^2=1$ for $z\sim\mathcal{N}(0,1)$. Both $a$ and $w$ follow [[Gradient flow on the population loss|gradient flow on the risk]] $R=\frac12\mathbb{E}(f(x)-y)^2$, with [[Weight decay (definition)|weight decay]] of strength $\lambda\ge0$. Let

$$c=\lvert\mathbb{E}\,\varphi(z)h_\kappa(z)\rvert>0,\qquad s=\frac{\langle w^\star,w\rangle}{\lVert w\rVert},\qquad q=\lVert w_0\rVert^2-a_0^2,\qquad r=\frac{\lvert a_0\rvert}{\lVert w_0\rVert}.$$

[[Output weight of the right sign and a small positive overlap at the start|The sign of $a_0$ is that of $\mathbb{E}\,\varphi(z)h_\kappa(z)$, and the overlap $s_0$ at the start is positive and tends to zero]]. (If $s_0<0$, the neuron finds $-w^\star$ in the same way, because $\kappa$ is even. If $a_0$ has the other sign, the overlap falls to zero and the direction is never found, except in the third row: there the output weight changes its sign, and the time is the same. A random start has the right sign with probability one half.) Without weight decay $\lVert w\rVert^2-a^2$ is a [[Conserved quantity|conserved quantity]], so it keeps the value $q$.

**Theorem.** Fix $a_0\ne0$, $\lVert w_0\rVert$, $\lambda$ and a value $s_1\in(0,1)$. Let $T$ be the time at which the overlap $s$ reaches $s_1$. As $s_0\to0$,

| | time $T$ | for random weights, $s_0\sim d^{-1/2}$ |
|---|---|---|
| output weight larger: $\lambda=0$, $q<0$ | $\dfrac{2(\kappa-2)}{\lvert q\rvert}\log\dfrac1{s_0}+O(1)$ | $\log d$ |
| equal: $\lambda=0$, $q=0$ | $\dfrac{1+o(1)}{\kappa(\kappa-2)\,c}\;s_0^{-(\kappa-2)}$ | $d^{(\kappa-2)/2}$ |
| first layer larger: $\lambda=0$, $q>0$ | $\dfrac{(1+o(1))\,q}{4\kappa(\kappa-1)\,c^2}\;s_0^{-2(\kappa-1)}$ | $d^{\kappa-1}$ |
| any sizes with weight decay: $\lambda>0$ | $\dfrac{(1+o(1))\,\mathrm{e}^{q/4\lambda}}{\kappa(\kappa-2)\,c\,r}\;s_0^{-(\kappa-2)}$ | $d^{(\kappa-2)/2}$ |

```figure
id: layer-balance-search-time
title: Time for a ReLU neuron to find a hidden direction, by which of its layers starts larger
about: The three leading terms of the theorem for the Hermite polynomial of degree κ and no weight decay, over the overlap at the start from 0.001 to 0.3. The two squared layer norms add up to two and differ by the size of the control. The coefficient c is (κ − 3)!!/√(2πκ!).
x: overlap *s*₀ at the start | 0.001 .. 0.3 | log
y: time until the direction is found | 1 .. 1e20 | log
control: k | degree *κ* | 4, 6 | 4
control: q | difference of the squared norms | 0.1 .. 1.9 step 0.1 | 1
let: c = if(k > 5, 3, 1) / sqrt(2 * pi * gamma(k + 1))
series: first layer larger | q / (4 * k * (k - 1) * c^2) * x^(-2 * (k - 1))
series: equal layers | x^(-(k - 2)) / (k * (k - 2) * c)
series: output weight larger | 2 * (k - 2) / q * ln(1 / x)
```

> [!notation]
> - $a$ — the output weight of the neuron.
> - $h_\kappa$ — the normalized Hermite polynomial of degree $\kappa$.
> - $\kappa$ — the degree of the label, an even number from four on. It is the information exponent.
> - $z$ — a standard Gaussian variable.
> - $c$ — the size of the Hermite coefficient of degree $\kappa$ of the ReLU.
> - $s$ — the overlap: the cosine of the angle between the weight vector and the hidden direction. $s_0$ is its value at the start and $s_1$ the value that counts as found.
> - $q$ — the squared length of the weight vector less the square of the output weight, at the start. With a time as its index it is that at this time.
> - $r$ — the size of the output weight over the length of the weight vector, at the start.
> - $T$ — the time at which the overlap reaches $s_1$. $T_0$ is what it would be if the ratio of the layers kept its value $r$.
> - $\xi$ — in the remarks, half of $q$ times $T_0$.

## Proof

**Two equations.** The Hermite polynomials of different degrees are orthogonal, so $\mathbb{E}[\varphi(\langle w,x\rangle)\,y]$ has the size $c\,\lVert w\rVert s^\kappa$ and the sign of $\mathbb{E}\,\varphi(z)h_\kappa(z)$. This is also the sign of $a$. So nothing changes if we write $a$ for $\lvert a\rvert$ and take the sign to be positive. With $\mathbb{E}\,\varphi(\langle w,x\rangle)^2=\frac12\lVert w\rVert^2$ the risk is

$$R=\tfrac14a^2\lVert w\rVert^2-c\,a\lVert w\rVert s^\kappa+\tfrac12\mathbb{E}\,y^2 .$$

Its gradient flow with weight decay is

$$\dot a=-\tfrac12a\lVert w\rVert^2+c\lVert w\rVert s^\kappa-\lambda a,\qquad\frac{\mathrm{d}}{\mathrm{d}t}\lVert w\rVert=-\tfrac12a^2\lVert w\rVert+c\,a\,s^\kappa-\lambda\lVert w\rVert,\qquad\dot s=\kappa c\,\frac{a}{\lVert w\rVert}\,s^{\kappa-1}(1-s^2).$$

So $\lVert w\rVert^2-a^2$ equals $q_t=q\,\mathrm{e}^{-2\lambda t}$, and with $\beta=a/\lVert w\rVert$

$$\dot\beta=-\tfrac12q_t\,\beta+c\,s^\kappa(1-\beta^2),\qquad\dot s=\kappa c\,\beta\,s^{\kappa-1}(1-s^2).\tag{1}$$

Neither $\beta$ nor $s$ reaches zero, so $s$ increases. We write $J(\varepsilon)=\int_\varepsilon^{s_1}\frac{\mathrm{d}s}{s^{\kappa-1}(1-s^2)}$ for $0<\varepsilon<s_1$. This is $\frac{1+o(1)}{\kappa-2}\,\varepsilon^{-(\kappa-2)}$ as $\varepsilon\to0$, and by the second equation

$$\kappa c\int_{[0,T]}\beta\,\mathrm{d}t=J(s_0).\tag{2}$$

**Equal layers.** If $\lambda=0$ and $q=0$, then $\beta=1$ solves (1), and (2) is the claim.

**Output weight larger.** Let $\lambda=0$, $q<0$ and $\mu=\frac12\lvert q\rvert$. At $\beta=1$ the first equation gives $\dot\beta=\mu>0$, so $\beta>1$ always. Then $\frac{\mathrm{d}}{\mathrm{d}t}\log\beta\le\mu$, and

$$\frac{\mathrm{d}}{\mathrm{d}t}\log\beta\ge\mu-c\,s^\kappa\beta,\qquad\int_{[0,T]}c\,s^\kappa\beta\,\mathrm{d}t=\int_{s_0}^{s_1}\frac{s\,\mathrm{d}s}{\kappa(1-s^2)}\le\frac1{2\kappa}\log\frac1{1-s_1^2}.$$

So $C^{-1}r\,\mathrm{e}^{\mu t}\le\beta\le r\,\mathrm{e}^{\mu t}$ up to the time $T$. With (2), $\mathrm{e}^{\mu T}-1$ lies between two positive constants times $s_0^{-(\kappa-2)}$. Hence $T=\frac{\kappa-2}{\mu}\log\frac1{s_0}+O(1)$.

**First layer larger.** Let $\lambda=0$, $q>0$ and $\mu=\frac12q$. Then $\beta<1$ always, since $\dot\beta<0$ at $\beta=1$. Put $\beta_\star=\frac{c}{\mu}s^\kappa$, so that the first equation of (1) is $\dot\beta=-\mu(\beta-\beta_\star)-c\,s^\kappa\beta^2$.

*From below.* As $s$ increases, so does $\beta_\star$, and therefore $\beta\le r\,\mathrm{e}^{-\mu t}+\beta_\star$. With $s\ge s_0$ this gives

$$\frac{\mathrm{d}}{\mathrm{d}t}s^{-2(\kappa-1)}=-2(\kappa-1)\,\kappa c\,\beta\,s^{-\kappa}(1-s^2)\ \ge\ -2(\kappa-1)\,\kappa c\Bigl(r\,\mathrm{e}^{-\mu t}s_0^{-\kappa}+\frac{c}{\mu}\Bigr).$$

Integrated from $0$ to $T$ this is $\frac{2\kappa(\kappa-1)c^2}{\mu}\,T\ge s_0^{-2(\kappa-1)}-s_1^{-2(\kappa-1)}-O(s_0^{-\kappa})$. Since $\kappa<2(\kappa-1)$, this is the lower half of the claim.

*From above.* Let $\Delta=\max(\beta_\star-\beta,0)$. For small $s_0$ it starts at zero. Where it is positive, $\beta<\beta_\star$ and hence $\dot s/s\le\kappa c\,\beta_\star s^{\kappa-2}$, so

$$\frac{\mathrm{d}\Delta}{\mathrm{d}t}\le-\mu\Delta+\kappa\,\beta_\star\,\frac{\dot s}{s}+c\,s^\kappa\beta_\star^2\le-\mu\Delta+C\,s^{3\kappa-2}.$$

As $s$ increases, $\Delta\le\frac{C}{\mu}s^{3\kappa-2}$, and so $\beta\ge\beta_\star\,(1-Cs^{2\kappa-2})$. Take a small $\varepsilon$ and the time $\tau_\varepsilon$ at which $s=\varepsilon$. Until then $\dot s\ge\frac{\kappa c^2}{\mu}\,s^{2\kappa-1}(1-C\varepsilon^2)$, which gives

$$\tau_\varepsilon\le\frac{\mu\,s_0^{-2(\kappa-1)}}{2\kappa(\kappa-1)c^2\,(1-C\varepsilon^2)} .$$

After $\tau_\varepsilon$ the number $\beta$ stays above a positive bound that depends on $\varepsilon$ only. It is at least $\frac{c}{2\mu}\varepsilon^\kappa$ at that time, and $\dot\beta\ge-\mu\beta+c\,\varepsilon^\kappa(1-\beta^2)$ is positive for small $\beta$. So the time from $\varepsilon$ to $s_1$ is bounded for fixed $\varepsilon$. Let first $s_0\to0$ and then $\varepsilon\to0$.

**Weight decay.** Let $\lambda>0$ and $\bar\beta_t=r\exp\bigl(-\frac{q}{4\lambda}(1-\mathrm{e}^{-2\lambda t})\bigr)$. This solves the first equation of (1) without its last term, it lies between two positive constants, and it tends to $\beta_\infty=r\,\mathrm{e}^{-q/4\lambda}$ at the rate $\mathrm{e}^{-2\lambda t}$. By (1)

$$\log\frac{\beta}{\bar\beta_t}=\int_0^t\frac{c\,s^\kappa(1-\beta^2)}{\beta}\,\mathrm{d}t'=\int\frac{s\,(1-\beta^2)}{\kappa\,\beta^2(1-s^2)}\,\mathrm{d}s ,$$

where the last integral runs over the overlaps passed so far. As long as $s\le\varepsilon$ and $\beta$ is within a factor two of $\bar\beta_t$, it is at most $C\varepsilon^2$ in size. For small $\varepsilon$ the factor two is therefore never reached, and $\beta=\bar\beta_t(1+O(\varepsilon^2))$ up to the time $\tau_\varepsilon$ at which $s=\varepsilon$. As in (2), $\kappa c\,\beta_\infty\,(\tau_\varepsilon+O(1))(1+O(\varepsilon^2))=J(s_0)-J(\varepsilon)$. After $\tau_\varepsilon$, (1) shows that $\beta$ cannot fall below $\mathrm{e}^{-\lvert q\rvert/4\lambda}$ times the smaller of one and its value at $\tau_\varepsilon$, so the time from $\varepsilon$ to $s_1$ is bounded for fixed $\varepsilon$. Let first $s_0\to0$ and then $\varepsilon\to0$. $\blacksquare$

> [!notation]
> - $\beta$ — the size of the output weight over the length of the weight vector, at time $t$.
> - $\mu$ — half the size of $q$.
> - $\varepsilon$ — a small overlap.
> - $J(\varepsilon)$ — an integral over the overlap from $\varepsilon$ to $s_1$.
> - $\beta_\star$ — the value that $\beta$ would settle at if $s$ stood still.
> - $\Delta$ — how far $\beta$ is below $\beta_\star$.
> - $C$ — a constant that does not depend on $s_0$ or $\varepsilon$. It may differ from place to place.
> - $\tau_\varepsilon$ — the time at which the overlap is $\varepsilon$.
> - $\bar\beta_t$ — the course of $\beta$ without a signal.
> - $\beta_\infty$ — the limit of this course.

## Remarks

- **Why the sign decides.** Until the direction is found, the output of the neuron is nothing but error, and training drives the product $\lvert a\rvert\lVert w\rVert$ to zero. The conserved difference decides which factor gives way. If it is the weight vector, it becomes short and turns ever faster. If it is the output weight, the neuron falls silent, and then it needs a time of the order $s_0^{-2(\kappa-1)}$. Up to a constant this is the least that [[Behind a narrow first layer every network that starts at the level of a constant needs a time polynomial in the dimension to find a hidden direction|any network that starts silent]] has to wait.
- **Between the cases.** Without weight decay the change from one law to the next happens where $\lvert q\rvert$ is of the order $s_0^{\kappa-2}$. Let $s_0\to0$ while $r$ is fixed or tends to a positive limit, let $T_0=s_0^{-(\kappa-2)}/(\kappa(\kappa-2)cr)$, and let $\xi=\frac12qT_0$ be fixed. (If the sizes of the weights are fixed, then $r\to1$. If $r\ne1$ is fixed, both weights start small.) For $\xi<1$, of either sign, $\beta=r\,\mathrm{e}^{-qt/2}(1+O(\varepsilon^2))$ up to $\tau_\varepsilon$, as in the last part of the proof, and (2) gives $T/T_0\to-\log(1-\xi)/\xi$. This is the factor by which [[Weight decay stretches the escape from a small start by an explicit factor and prevents it above a critical strength|weight decay delays the escape from a small start]]. For $\xi>1$ the output weight fades first. The overlap comes nearly to rest at $s_0(1-1/\xi)^{-1/(\kappa-2)}$, and from there the neuron needs the time of the third row with this number in the place of $s_0$. That is longer than $T_0$ by a factor of the order $s_0^{-2}$, so the time jumps between the second law and the third.
- **Finding is not fitting.** One ReLU neuron cannot represent $h_\kappa$. When it has found the direction, its risk is still at least $\frac12\mathbb{E}\,y^2-c^2$, and $c^2=0.0066$ for $\kappa=4$. The theorem is about the time to find the direction, which other neurons or a second stage of training could use.
- **With weight decay the weights are gone by then.** Without a signal both weights fall like $\mathrm{e}^{-\lambda t}$, and the time in the last row is long. The direction of the weight vector keeps turning, since the sizes enter (1) only through $q_t$, which fades as well. The output at the time $T$ is of the order $\mathrm{e}^{-2\lambda T}$. Once $s$ and $\beta$ are near one, both weights grow at the rate $c-\lambda$ as long as they are small. So for $\lambda<c$, which is $0.081$ at $\kappa=4$, the output comes back after a further time of about $\frac{\lambda}{c-\lambda}T$, and the risk ends at $\frac12\mathbb{E}\,y^2-(c^2-\lambda^2)$. For $\lambda\ge c$ it never comes back, and the last row describes a direction and no useful network.
- **Several neurons.** The theorem is about one neuron. In a network the outputs of the others change the error, and what remains of the first row then is not settled here.
- **Where it comes from.** The theorem is part of Law 7 of *Seven laws of learning dynamics*, an unpublished manuscript that was given to this wiki on 25 December 2026. It has the table with its constants and the factor of the remark "Between the cases", and it comes with proofs in Lean 4, which were not compiled here. The proof above was written for this page.
- **What was known.** That the sign of the conserved difference decides which layer moves is the picture of [[kunin2024get]], who solve a linear neuron exactly. For a ReLU neuron and a ReLU teacher, Theorem 3.1 of [[wang2026hidden]] shows that the time to align is of the order $1/\lvert q\rvert$ if the output weight is larger and $\lvert q\rvert$ if the weight vector is, for a fixed overlap at the start and large $\lvert q\rvert$. Remark A.2 of the same paper shows that weight decay shrinks the difference like $q\,\mathrm{e}^{-2\lambda t}$ and leaves the form of the equation for the direction unchanged, so that the slow law lasts only while $\lambda\lvert q\rvert$ is small. The two powers of the dimension are known for a unit weight vector, where the design of the training chooses between them: $d^{(\kappa-2)/2}$ if the output weight is fixed ([[simsek2024learning]], Theorem 2.1), and $d^{\kappa-1}$ if the output follows the overlap ([[pillaudvivien2025joint]], Lemma 6). New in the manuscript, as far as we could find, are the logarithmic time for $\kappa\ge4$, the statement that the start of one and the same training chooses the power, the constants, and the time with weight decay in the last row.
