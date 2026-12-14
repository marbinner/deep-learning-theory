---
type: result
summary: Under independent Gaussian starts and unit output scale, the chance of both a near tie in predicted growth times and an initial output below the first prediction threshold vanishes as width grows.
rigor: proved
kind: corollary
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Two-layer network with an output scale]]", "[[Independent standard Gaussian entries of the weight matrices]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Width to infinity with the sample size fixed]]"]
uses: ["[[The number of neurons near the first growth time on the tetrahedron has a geometric limit]]"]
quantity: ["[[Growth time of a neuron on tetrahedral inputs]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Can increasing the width replace [[Matching growth times fills eight directions under gradient flow on tetrahedral inputs|matching the growth times]] when looking for two early neurons in a network that starts below the prediction threshold?

Take the [[Tetrahedral inputs with unit labels|four tetrahedral inputs]] and a bias-free two-layer network with output scale one. Independently for each neuron draw $\xi_j=(a_j,w_j)$ from $\mathcal{N}(0,I_4)$ and multiply both layers by $\varepsilon>0$. Its actual output at initialization is

$$f_0(x)=\sum_{j=1}^m \varepsilon a_j\varphi(\varepsilon w_j^\top x),\qquad
\varphi(z)=z^2\tanh z.$$

Let $T_{(1)}$ and $T_{(2)}$ be the two smallest [[Growth time of a neuron on tetrahedral inputs|predicted growth times]] computed from the unscaled draws. Use the threshold $\varepsilon^2$ from the [[The first prediction threshold on the tetrahedron selects the earliest neurons in equal shares|fixed-width first prediction result]]. The [[Neuron contributions on the tetrahedron follow an inverse square law near the first growth time|fixed-width inverse square law]] motivates testing gaps on the scale of $\varepsilon$. For any fixed $h>0$ and any deterministic choice of $\varepsilon$ tending to zero as $m\to\infty$,

$$\mathbb{P}\!\left(T_{(2)}-T_{(1)}\leq h\varepsilon,\quad
\max_{1\leq i\leq 4}|f_0(x_i)|\leq\varepsilon^2\right)\to 0.$$

> [!notation]
> - $\varepsilon$ — the scale multiplying all initial parameters.
> - $\xi_j$ — the four unscaled standard Gaussian parameters of neuron $j$.
> - $T_{(j)}$ — the $j$-th smallest predicted growth time among these draws.
> - $a_j$ — the output weight of neuron $j$ before scaling.
> - $z$ — the argument of the activation.
> - $s$ — a fixed upper bound on the scaled window length.
> - $h$ — a fixed multiple of the initialization scale defining a near tie on the scaled clock.

## Proof

Split the widths according to whether $\varepsilon\leq m^{-1/8}$. The exponent is chosen only to separate the two estimates below.

**For $\varepsilon\leq m^{-1/8}$ the near tie is unlikely.** Multiplying the window length $h\varepsilon$ by $c(\log m)^2$ gives at most $chm^{-1/8}(\log m)^2$, which tends to zero. For any fixed $s>0$ the near tie then requires at least two neurons in the [[The number of neurons near the first growth time on the tetrahedron has a geometric limit|window of scaled length]] $s$ for all sufficiently large widths. The limiting probability of that count is $1-\exp(-s)$. Sending $s$ down to zero gives the claim.

**For $\varepsilon>m^{-1/8}$ a small initial output is unlikely.** It suffices to use the first input. Write $v_j=w_j^\top x_1$. The $v_j$ are independent standard normals since $x_1$ has norm one. Given these projections, $f_0(x_1)/\varepsilon^2$ is centered Gaussian by independence of the output weights. Its conditional variance is

$$\sigma_m^2=\varepsilon^2\sum_{j=1}^m v_j^4\tanh^2(\varepsilon v_j).$$

Put $\gamma=\mathbb{P}(1\leq|v_1|\leq 2)>0$. With probability tending to one, at least $\gamma m/2$ of the projections have absolute value between one and two, by the law of large numbers. For all sufficiently small $\varepsilon$, each such projection satisfies $|\tanh(\varepsilon v_j)|\geq\varepsilon/2$, since $\tanh(\varepsilon)/\varepsilon\to 1$ and the function is increasing. On this event,

$$\sigma_m^2\geq \frac{\gamma}{8}m\varepsilon^4>\frac{\gamma}{8}\sqrt{m}.$$

The probability that a centered Gaussian lies in the interval from $-1$ to $1$ is at most twice its peak density, here $2/(\sqrt{2\pi}\sigma_m)$. This bound tends to zero on the event above, and its complement has vanishing probability. Thus even the first input is unlikely to meet the threshold.

In each range the intersection is bounded by the probability of one of its events. The argument needs no independence between the gap and the initial output.

> [!notation]
> - $v_j$ — projection of the unscaled input weights of neuron $j$ on the first tetrahedral input.
> - $\gamma$ — the probability that the absolute value of a standard normal is between one and two.

## Remarks

The joint probability can vanish even if near ties are common conditional on a rare small output. Matching times changes the distribution of the starting parameters. Normalizing the sum of neurons by a factor depending on width also changes the argument. Whether the two fastest neurons actually contribute together later in training requires a separate analysis of the coupled dynamics.
