---
type: definition
kind: object
summary: A synthetic binary classification task whose inputs are twelve binary coordinates on a sphere and whose label is a noisy threshold of a spherically symmetric function.
axis: [data, target]
source: "[[shwartz2017opening]]"
locator: "Section 3.1"
review: draft
---

The **spherically symmetric binary task on twelve binary inputs** is a synthetic classification problem. Its inputs are the $2^{12}$ binary vectors that represent twelve points equally spaced on a two-dimensional sphere, and its label is obtained by evaluating a spherically symmetric real-valued function of the input, comparing it with a threshold, and softening the resulting step through a sigmoid. The threshold makes the two labels equally likely, and the sigmoid is steep enough that the mutual information between input and label is about 0.99 bits, or about 0.69 nats. The task is invariant under rotations of the sphere, so its inputs fall into 64 orbits of the rotation group.

```quote
To simplify our analysis, the tasks were chosen as binary decision rules which are invariant under $O(3)$ rotations of the sphere, with 12 binary inputs that represent 12 uniformly distributed points on a 2D sphere. [...] To generate the input-output distribution, $P(X,Y)$, we calculated a spherically symmetric real valued function of the pattern $f(x)$ (evaluated through its spherical harmonics power spectrum [Kazhdan et al. (2003)]) and compared it to a threshold, $\theta$, and apply a step $\Theta$ function to obtain a $\{0,1\}$ label: $y(x)=\Theta(f(x)-\theta)$. We then soften it to a stochastic rule through a standard sigmoidal function, $\psi(u)=1/(1+\exp(-\gamma u))$, as: $$p(y=1|x)=\psi(f(x)-\theta)~.$$ [...] The threshold $\theta$ was selected such that $p(y=1)=\sum_{x}p(y=1|x)p(x)\approx 0.5$, with uniform $p(x)$. The sigmoidal gain $\gamma$ was high enough to keep the mutual information $I(X;Y)\approx 0.99$ bits.
```

## Remarks

- The source writes the input `X`, the label `Y`, the threshold `\theta` and the gain `\gamma`; this note describes them in words, and the formulas in the quote are the source's.
- The label is not a deterministic function of the input: the sigmoid gives both labels positive probability at every input. The assumption [[The label is a deterministic function of the input]] therefore does not hold here.
- The source repeats the experiment on a non-symmetric committee machine and reports the same two phases (Section 4); this note fixes the symmetric task that its main figures use.