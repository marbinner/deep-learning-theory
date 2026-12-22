---
type: result
summary: Under the ridge penalty that keeps a two-layer network close to its mean-field limit at all times, the distance between any two neurons shrinks exponentially, so the network ends up computing nearly what one unit computes.
rigor: proved
kind: proposition
provenance: original
author: "Claude Opus 5.6 (claude-opus-5-6)"
date: "2026-12-22"
assumes: ["[[Bounded unit with a bounded gradient that is Lipschitz]]", "[[Ridge penalty above the contraction threshold of the neurons]]", "[[One-pass SGD]]", "[[Squared loss]]", "[[Bounded inputs and labels]]"]
independent-of: [target, initialization, regime]
uses: ["[[Mean-field limit (definition)]]"]
models: ["[[Two-layer network]]"]
about: ["[[Mean-field limit]]"]
review: draft
---

Take a two-layer network with $m$ units, $f_m(x;\theta)=\frac1m\sum_{j=1}^m\upsilon(x;\theta_j)$, where the unit $\upsilon$ is [[Bounded unit with a bounded gradient that is Lipschitz|bounded with a bounded Lipschitz gradient]]. Train it by [[One-pass SGD|one-pass SGD]] on the [[Squared loss|squared loss]] with a ridge penalty, by the update

$$\theta_j\leftarrow\Bigl(1-\frac{\eta\lambda}{m}\Bigr)\theta_j+\frac{\eta}{m}\bigl(y-f_m(x;\theta)\bigr)\nabla_\theta\upsilon(x;\theta_j),$$

with [[Bounded inputs and labels|labels bounded by $A$]] and a penalty $\lambda$ [[Ridge penalty above the contraction threshold of the neurons|above the contraction threshold $\lambda_\star$]]. Let $\theta_j^k$ be the parameters of neuron $j$ after $k$ steps and $\theta^k$ those of all neurons together, and let

$$q=\Bigl|1-\frac{\eta\lambda}{m}\Bigr|+\frac{\eta}{m}(A+M_\upsilon)\Lambda_{\mathrm{par}} .$$

Then $q<1$. For every initialization, every sequence of examples, all neurons $i$ and $j$ and every step $k$,

$$\lVert\theta_i^k-\theta_j^k\rVert\leq q^k\,\lVert\theta_i^0-\theta_j^0\rVert ,$$

and the network computes nearly what its unit $j$ alone computes: for every input $x$,

$$\bigl|f_m(x;\theta^k)-\upsilon(x;\theta_j^k)\bigr|\leq G_\upsilon\,q^k\,\max_{i}\lVert\theta_i^0-\theta_j^0\rVert .$$

If $m\geq\eta\lambda$, then $q^k\leq\exp\bigl(-\eta\,(\lambda-(A+M_\upsilon)\Lambda_{\mathrm{par}})\,k/m\bigr)$. In the training time $k/m$ of the [[Mean-field limit (definition)|mean-field limit]], the neurons therefore merge at an exponential rate that is larger than $\eta G_\upsilon^2$, however wide the network is.

> [!notation]
> - $q$ — a bound on the factor by which one step multiplies the distance between two neurons.

## Proof

**One step.** Two neurons of one network see the same example and the same output $f_m(x;\theta)$. Subtracting their updates gives

$$\theta_i^{k+1}-\theta_j^{k+1}=\Bigl(1-\frac{\eta\lambda}{m}\Bigr)\bigl(\theta_i^k-\theta_j^k\bigr)+\frac{\eta}{m}\bigl(y-f_m(x;\theta^k)\bigr)\bigl(\nabla_\theta\upsilon(x;\theta_i^k)-\nabla_\theta\upsilon(x;\theta_j^k)\bigr).$$

The label is at most $A$ in size and the output, an average of units, is at most $M_\upsilon$, so the residual is at most $A+M_\upsilon$. The gradient of the unit is Lipschitz in the parameters with constant $\Lambda_{\mathrm{par}}$. The norm of the right-hand side is thus at most $q\,\lVert\theta_i^k-\theta_j^k\rVert$, and the first bound follows by induction.

**The factor is below one.** The condition on the penalty is $\lambda_\star<\lambda<2m/\eta-\lambda_\star$ with $\lambda_\star=(A+M_\upsilon)\Lambda_{\mathrm{par}}+G_\upsilon^2$. If $\eta\lambda\leq m$, then $q=1-\frac{\eta}{m}\bigl(\lambda-(A+M_\upsilon)\Lambda_{\mathrm{par}}\bigr)$, which is below one because $\lambda>\lambda_\star\geq(A+M_\upsilon)\Lambda_{\mathrm{par}}$. If $\eta\lambda>m$, then $q=\frac{\eta}{m}\bigl(\lambda+(A+M_\upsilon)\Lambda_{\mathrm{par}}\bigr)-1\leq\frac{\eta}{m}(\lambda+\lambda_\star)-1<1$.

**The output.** The difference $f_m(x;\theta^k)-\upsilon(x;\theta_j^k)$ is the average over $i$ of $\upsilon(x;\theta_i^k)-\upsilon(x;\theta_j^k)$, and the unit is Lipschitz in its parameters with constant $G_\upsilon$.

**The rate.** If $\eta\lambda\leq m$, the inequality $\log q\leq q-1$ gives the exponential bound, and $\lambda-(A+M_\upsilon)\Lambda_{\mathrm{par}}>G_\upsilon^2$.

## Remarks

- This is a price of [[With a strong ridge penalty a two-layer network trained by SGD stays close to its mean-field limit at all times]], which uses the same condition. The condition keeps two networks that see the same examples together, and for the same reason it brings the neurons of one network together. The network stays close to its limit, so the neurons of the limit merge too. At late times both have little more than one unit to fit the target with.
- The proof does not use that the examples are drawn at random or seen only once, and of the data it uses only the bound on the labels. The bound holds for any inputs, as long as the bounds on the unit hold there, and for any order of the examples.
- The statement says nothing about penalties below the threshold. There the bound on $q$ can exceed one, and neurons may stay apart.
