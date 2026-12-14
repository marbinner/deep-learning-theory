---
type: result
rigor: proved
kind: theorem
assumes: ["[[Parity after a planar rotation with independent label noise]]", "[[Fixed finite width]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]"]
independent-of: [initialization, algorithm]
quantity: ["[[Change in population loss from a neuron at fixed weights]]"]
uses: ["[[Change in population loss from a neuron at fixed weights]]", "[[The test effect of a cubic neuron on spherical parity data has a closed form]]"]
architectures: ["[[Multilayer perceptron]]"]
summary: With the plane known, one confidence region from the training labels gives simultaneous gain intervals at every checkpoint.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use [[Parity after a planar rotation with independent label noise|spherical parity]] with known third axis and unknown angle and sign mean. In the [[The test effect of a cubic neuron on spherical parity data has a closed form|cubic gain formula]], replace $A$ by

$$\hat A=\frac{\pi}{2n}\sum_i y_i\operatorname{sign}(x_{i,3})
\begin{pmatrix}\sin(2\omega_i)\\ \cos(2\omega_i)\end{pmatrix}.$$

Call the resulting [[Change in population loss from a neuron at fixed weights|gain estimate]] $\hat\Delta$. For any fixed $0<\alpha<1$, with probability at least $1-\alpha$ over the sample, **simultaneously** for every cubic neuron and every finite cubic background,

$$|\hat\Delta(g,\chi)-\Delta(g,\chi)|
\le \frac{\pi}{2}\sqrt{\frac{2\log(4/\alpha)}{n}}
\big(|M_1(\chi)|+|M_2(\chi)|\big).$$

The weights and the choice of checkpoint may depend on that same sample. An interval excluding zero determines a sign on this event.

If the angle is known to be zero, a separate one-coordinate procedure uses $\hat\beta=n^{-1}\sum_i y_i\psi_0(x_i)$. Intersect the interval of radius $\sqrt{2\log(2/\alpha)/n}$ about $\hat\beta$ with $[-1,1]$. Evaluate the formula with $A=(\beta,0)$ at both endpoints and sort. This interval has the same simultaneous guarantee in the zero-angle model.

> [!notation]
> - $\alpha$ — chosen failure probability for one procedure on one training sample.
> - $\hat A$, $\hat\beta$, $\hat\Delta$ — estimated angular coefficients, axis sign mean and gain.

## Proof

**The two means.** The azimuth is uniform. For the shifted azimuth $\omega+\gamma$, the mean absolute sine of twice this angle is $2/\pi$. The cosine times the sign of the sine averages to zero by reflection. Resolving the unshifted sine and cosine in these shifted coordinates and averaging over the independent sign gives $\mathbb E\hat A=A$.

**A common event.** For a variable $V$ in $[-1,1]$ let $F(u)=\log\mathbb E\exp(u(V-\mathbb EV))$. Then $F(0)=F'(0)=0$. Differentiating twice gives the variance under weights proportional to $\exp(uV)$, at most one since the second moment is at most one. Thus $F(u)\le u^2/2$. Independence and Markov's inequality bound the probability that a sample mean exceeds its expectation by $r>0$ by $\exp(nu^2/2-nur)$ for $u>0$. Put $u=r$ and apply the same argument to $-V$ for the lower tail.

Apply this to each unscaled coordinate and take a union bound over the two tails of both means. After multiplying by $\pi/2$, each coordinate error is at most $(\pi/2)\sqrt{2\log(4/\alpha)/n}$ on one event of probability at least $1-\alpha$. The prediction terms cancel in the difference of gains. Bounding the remaining inner product on this event proves the assertion for every pair of functions at once. For the known angle, $y_i\psi_0(x_i)$ is the noise sign. Two tails suffice and the gain is affine in its mean. ∎

> [!notation]
> - $V$, $F$, $u$, $r$ — bounded observation, centered log moment generating function, its argument and positive deviation.

## Remarks

A forecast before training supplies a predicted feature and background. The interval then concerns those two functions. Applying it to the actual neuron requires its actual weights or a separate bound on the error in predicting them. In particular, a confident sign under the wrong axis assumption has no coverage guarantee.
