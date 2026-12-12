---
type: definition
kind: object
family: activation
formula: "x\\Phi(x)"
smooth: yes
monotone: no
bounded: no
positively-homogeneous: no
polynomial: no
gated: no
summary: "The Gaussian error linear unit, the activation that multiplies its input by the standard normal cumulative distribution function."
aliases: [Gaussian error linear unit]
axis: architecture
source: "[[hendrycks2016gaussian]]"
locator: "Section 2"
review: draft
---

**The Gaussian error linear unit** (GELU) is the activation

$$\varphi(x) = x\,\Phi(x),$$

where $\Phi$ is the cumulative distribution function of the standard normal distribution, so that $\Phi(x)$ is the probability that a standard normal random variable is at most $x$. Since that function is usually computed with the error function, the activation is also written

$$\varphi(x) = x \cdot \frac{1}{2}\left[1 + \operatorname{erf}\left(x/\sqrt{2}\right)\right].$$

Unlike the rectifier, which multiplies its input by zero or one according to the sign of the input, GELU multiplies it by $\Phi(x)$, a number between zero and one that increases with $x$: the input is weighted by how much greater it is than other inputs. The source motivates the function as the expected value of multiplying the input by a zero-one mask whose success probability is $\Phi(x)$, and it is therefore the deterministic counterpart of that stochastic regularizer.

```quote
We often want a deterministic decision from a neural network, and this gives rise to our new nonlinearity. The nonlinearity is the expected transformation of the stochastic regularizer on an input $x$, which is $\Phi(x)\times Ix+(1-\Phi(x))\times 0x=x\Phi(x)$. Loosely, this expression states that we scale $x$ by how much greater it is than other inputs. Since the cumulative distribution function of a Gaussian is often computed with the error function, we define the Gaussian Error Linear Unit (GELU) as

$$\text{GELU}(x)=xP(X\leq x)=x\Phi(x)=x\cdot\frac{1}{2}\left[1+\text{erf}(x/\sqrt{2})\right].$$
```

> [!notation]
> - $\Phi$ — the cumulative distribution function of the standard normal distribution.
> - $\operatorname{erf}$ — the error function.

## Remarks

- The function is smooth, so unlike the rectifier it is not piecewise linear, but it is not monotone: it decreases for sufficiently negative inputs before rising, so it takes negative values as well as positive ones, and it is unbounded above. The source calls it "non-convex, non-monotonic" and contrasts it with the rectifier and the exponential linear unit, which are convex and monotone and linear on the positive half-line.
- The source gives two cheaper approximations of $\Phi$, one a hyperbolic tangent of a cubic in $x$ and one a logistic function of a scaled input, and says it used the first in every experiment. They are approximations of the cumulative distribution function and not the definition.
- The same construction with the logistic distribution function in place of $\Phi$ gives the sigmoid linear unit, which the source calls the [[SiLU]] and reports as performing worse than the GELU but usually better than the rectifier and the exponential linear unit.
