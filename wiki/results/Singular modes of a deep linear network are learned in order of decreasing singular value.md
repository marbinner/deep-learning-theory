---
type: result
summary: For a training-aligned student the modes are learned from the largest singular value downwards, because the time to reach half of a mode's final strength falls as its singular value grows.
rigor: proved
kind: corollary
provenance: published
source: "[[lampinen2019analytic]]"
locator: "Section 3.1, Eq. (9) and the sharp-transition time stated after it"
assumes: ["[[Whitened inputs]]"]
uses: ["[[Training-aligned initialization]]", "[[Input-output correlation matrix]]", "[[Connectivity mode]]", "[[The learning time of a singular mode is inversely proportional to its singular value]]"]
models: ["[[Deep linear network]]"]
about: ["[[Learning dynamics of deep linear networks]]"]
review: draft
---

Let a three-layer deep linear network with [[whitened inputs]], [[input-output correlation matrix]] $C = \sum_{\alpha} s_\alpha u_\alpha v_\alpha^\top$ and a [[training-aligned initialization]] with initial strength $\rho_0$ be trained by [[Gradient descent (definition)|gradient descent]] on the squared error with a small learning rate $\eta$, which the source approximates by the gradient flow of its Equation (8). Then the strength of mode $\alpha$ at time $t$ is

$$\rho_\alpha(t) = \frac{s_\alpha \exp(2\eta s_\alpha t)}{\exp(2\eta s_\alpha t) - 1 + s_\alpha/\rho_0} ,$$

and the time at which it reaches half of its final strength, $\rho_\alpha(t) = s_\alpha/2$, is

$$t_{1/2} = \frac{1}{2\eta s_\alpha} \log \Bigl( \frac{s_\alpha}{\rho_0} - 1 \Bigr) .$$

For $s_\alpha \gg \rho_0$ this falls roughly as $1/s_\alpha$ as the singular value grows, so the modes of the training data are learned from the largest singular value downwards. The source's own criterion orders the modes by when each begins to be learned rather than by how far each has gone at a given time: at any training time the modes whose singular value exceeds the source's transition time $t/\tau$ have been learned and those below it have not.

```quote
We assume the student weights undergo batch gradient descent with learning rate $\lambda$ on the training error [...], which for small $\lambda$ is well approximated by the differential equations: [...] Thus we also consider a special class of training aligned (TA) initial conditions [...] As shown in (Saxe et al., 2013a), as the TA learns according to (8), the singular vectors of its composite map $\bf W$ remain unchanged, while the singular values evolve as $s^{\alpha}(t)=s(t,\hat{s}^{\alpha})$, where the learning curve function $s(t,\hat{s})$ as well as its functional inverse $t(s,\hat{s})$ is given by [...] Here the function $s(t,\hat{s})$ describes analytically how each training set singular value $\hat{s}$ drives the dynamics of the corresponding TA singular value $s$ [...] $s(t,\hat{s})$ is a sigmoidal learning curve that undergoes a sharp transition around time $t/\tau=\frac{1}{2\hat{s}}\ln{({\hat{s}}/\epsilon-1)}$ [...] This shows that TA learning corresponds to a singular mode detection wave which progressively sweeps from large to small singular values. At any given training time $t$, training data modes with singular values $\hat{s}>t/\tau$ have been learned, while those with singular values $\hat{s}<t/\tau$ have not.
```

## Proof

The learning curve is Equation (9) of the source, which is the curve of [[The learning time of a singular mode is inversely proportional to its singular value]] with the common initial strength $\rho_0$ in place of $\rho_\alpha(0)$. Setting $\rho_\alpha(t) = s_\alpha/2$ in the inverse of that curve gives $t_{1/2}$.

## Remarks

- The source describes the consequence as a wave of learning that sweeps from the largest singular values to the smallest as training proceeds.
- The result is stated for a student that already has the singular vectors of the data. The source reports that a randomly initialized student follows the same order with a lag, because it must align its singular vectors with the data's first, and that the lag is longer for deeper networks.
- The ordering is the source's for every mode: at any time the modes whose singular value exceeds the source's transition time $t/\tau$ have been learned and those whose singular value is below it have not (the quoted line 131 of its text). The factor $1/s_\alpha$ in $t_{1/2}$ is what the source's own estimate gives for a mode that starts well below its final strength, $s_\alpha \gg \rho_0$: there the ordering by singular value is also an ordering of the half-rise times. The expression for $t_{1/2}$ is not monotone in $s_\alpha$ when $s_\alpha$ is within a small factor of $\rho_0$: there every mode starts near its final value, and the ordering by half-rise times applies to the modes that start well below it.
- Equation (9) and the ordering above are for a single hidden layer, which the source says the results of its Section 3.1 assume. A deeper network has a different $t(s,\hat{s})$, which the source inverts numerically (Appendix A), and its randomly initialized student aligns its singular vectors more slowly.

> [!notation]
> - $\tau$ — the time constant of the source, the reciprocal of its learning rate; in the source's curve $t/\tau$ plays the part of the wiki's $\eta t$.
