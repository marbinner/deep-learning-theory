---
type: result
summary: "In simulations of one neuron learning another by online SGD, the standard deviation of the learning time stays near 7.5 units of d steps for d from 64 to 1024, and a shift in time puts every run near one curve."
rigor: empirical
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: random-delay-of-learning
assumes: ["[[Isotropic Gaussian covariates]]", "[[Smooth loss of a fixed number of input projections]]", "[[Gaussian weight vectors of about unit length]]", "[[Uninformative solution of the overlap equation that ends at a linearly unstable point]]", "[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[Squared loss]]"]
supports: ["[[Online SGD from a random start learns along a fixed curve after a random delay if the leading growth rate is simple]]"]
quantity: ["[[Order parameters of a teacher-student model]]"]
about: ["[[Effective dynamics of summary statistics]]", "[[Online learning dynamics in teacher-student models]]"]
models: ["[[Teacher-student setup]]"]
review: draft
---

A neuron $f(w^\top x)$ with $f(h)=1-\mathrm{e}^{-h^2/2}$ learns the neuron $f(w^{\star\top}x)$ with $\lVert w^\star\rVert=1$ by [[One-pass SGD|one-pass SGD]] on half the squared error, with the learning rate $1/d$ and label noise of standard deviation $0.3$. The weights start as independent Gaussian variables with variance $1/d$. A run has learned when $\lvert w^\top w^\star\rvert$ reaches $0.5$, and time is counted in units of $d$ steps. In this simulation:

1. **The prediction.** At the uninformative point $\lVert w\rVert^2=0.521$. The length comes to rest there at the rate $0.184$, and a small overlap grows at the rate $\mu=0.154$. Both the derivative of the closed equation and [[Online SGD from a random start learns along a fixed curve after a random delay if the leading growth rate is simple|formula (2) of the theorem]] give this $\mu$. The random start has the share $0.773$ in the variance of the amplitude $\Xi$, and the noise of the steps has the rest. The learning time should have the mean $\frac{\log d}{2\mu}+4.33$ and the standard deviation $7.21$.
2. **The mean** of the learning time minus $\frac{\log d}{2\mu}$ is 3.72, 4.22 and 4.29 for $d=64$, $256$ and $1024$.
3. **The spread does not shrink.** The standard deviation of the learning time is 7.50, 7.53 and 7.86 in these dimensions.
4. **The law.** At the times before which the theorem puts a quarter, half and three quarters of the runs, the share of the runs that have learned is 0.297, 0.518 and 0.755 for $d=64$, then 0.256, 0.523 and 0.746 for $256$, and 0.275, 0.525 and 0.757 for $1024$.
5. **One curve.** Take formula (1) of the theorem with the amplitude for which it learns when the run does. The curve that leaves the uninformative point is then shifted in time, and the way to this point is not. The largest distance between the formula and the run on the whole way, times $\sqrt d$, is 1.94, 2.01, 2.07 and 2.07 on average for $d=64$, $256$, $1024$ and $4096$. Over $300d$ steps it is 2.00, 2.08 and 2.16 for the first three.
6. **The closed equation from the run's own start gets the time wrong.** Started from the overlaps of the random weights of a run, it should miss the learning time of this run by 4.97 on average, for every large $d$. It does so by 5.93 for $d=64$ and 4.54 for $d=1024$.

> [!notation]
> - $w^\star$ — the weights of the neuron that gives the labels.
> - $\mu$ — the growth rate of a small overlap at the uninformative point.
> - $\Xi$ — the random amplitude with which a run leaves this point.

## Method

The experiment `random-delay-of-learning` runs with the checks of this repository. For Gaussian inputs, $\lVert w\rVert^2$ and $w^\top w^\star$ are a Markov chain whose law can be written with two projections of the input and an independent chi-squared variable for the rest of its length. The runs draw this chain, which is exact and does not need the weights. There are 1000 runs for $d=64$ and $256$, 400 for $1024$ and 20 for $4096$. A run is compared with its curve until 15 units of time after it has learned. The sixth item uses 100 runs for each of its dimensions, and the runs over $300d$ steps are 10 for each dimension. The closed equation is integrated by the fourth-order Runge–Kutta method with steps of $0.2$, and its Gaussian means are sums over a grid with the distance $0.5$. The distance is the root of the summed squares of the entries of the difference between the two overlap matrices, compared eight times in each unit of time. Tests of the repository compare the chain with SGD on the weights themselves in dimension 16, and the formula for the growth rate with the closed equation.

## Remarks

- **The errors of the numbers.** The standard error of the mean learning time is 0.24 for the first two dimensions and 0.39 for $d=1024$. That of the standard deviation is about 0.3 for the first two and 0.5 for $d=1024$, because the logarithm of a Gaussian variable has heavier tails than a Gaussian one. So the third item agrees with a spread that tends to the predicted $7.21$, and does not show changes of less than about half a unit. That of a share is at most 0.016 and 0.025. In the fifth item it is about 0.02 for $d=64$ and $256$, 0.03 for $1024$, 0.13 for $4096$ and 0.2 for the runs over $300d$ steps. So the small rise from $d=64$ to $1024$ is more than chance, and the other differences between these numbers mean nothing. In the sixth item it is about half a unit.
- **Agreement.** The numbers for $d=256$ and $1024$ agree with the prediction within these errors. For $d=64$ the runs learn about 0.6 units earlier than predicted.
- **What the experiment does not test.** The theorem says that the error of the shifted curve goes to zero, and gives no rate. The experiment finds the order $d^{-1/2}$ here. The length of $w$ comes to rest faster than an overlap grows. In the opposite case the remarks of the [[A process with small steps leaves an unstable point along a curve that a random amplitude selects|general theorem]] expect a larger error, and no run here has it.
- **How the curves look.** By the theorem about half of the runs learn within 25 units for $d=1024$, and a quarter need more than 30. The overlap of one run rises from a tenth to nine tenths of its final value within a fixed time that does not depend on the run. The average over runs rises more slowly, because the runs do so at different times.
- **Limits.** One activation, one learning rate, one noise level, one trained neuron. The activation has the information exponent two.
