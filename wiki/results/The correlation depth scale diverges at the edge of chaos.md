---
type: result
summary: In the ordered phase the correlation depth scale is minus one over the logarithm of the stretch factor, so it diverges as the edge of chaos is approached.
rigor: heuristic
provenance: published
source: "[[schoenholz2017deep]]"
locator: "Section 3, Eqs. (8) and (9)"
assumes: ["[[Gaussian initialization of a fully connected network]]", "[[Wide hidden layers]]", "[[Bounded activation]]", "[[Asymptotic depth]]"]
independent-of: [data, target, objective, algorithm]
architectures: ["[[Multilayer perceptron]]"]
quantity: ["[[Correlation depth scale]]"]
about: ["[[Edge of chaos]]"]
review: draft
---

Under [[Gaussian initialization of a fully connected network|Gaussian weights and biases]], in the [[wide hidden layers|limit of large width]], with a [[bounded activation]] and at [[asymptotic depth]], the [[correlation depth scale]] of a network in the ordered phase is

$$\xi_c = -\frac{1}{\log \chi_1},$$

where $\chi_1 < 1$ is the [[stretch factor]]. The expression is the reciprocal of the slope of the correlation map at complete correlation, taken with a minus sign, and it is positive exactly in the ordered phase. Since the edge of chaos is the curve $\chi_1 = 1$, the depth scale diverges as that curve is approached: the distance of the correlation to its fixed point then decays over a depth that is larger than any fixed number.

```quote
Thus, once again, we expect that for large $l$ this recurrence will have an exponential solution, $\epsilon^{l}\sim e^{-l/\xi_{c}}$, with $\xi_{c}$ given by [...] In the ordered phase $c^{*}=1$ and so $\xi_{c}^{-1}=-\log\chi_{1}$. Since the transition between order and chaos occurs when $\chi_{1}=1$ it follows that $\xi_{c}$ diverges at any order-to-chaos transition so long as $q^{*}$ and $c^{*}$ exist.
```

## Derivation

The source expands the correlation map of Eq. (4) about its fixed point and keeps the linear term, which gives the asymptotic recurrence of Eq. (8). The factor multiplying the distance to the fixed point is the derivative of the map at that point, which is the stretch factor when the fixed point is complete correlation. Writing the distance to the fixed point as a decaying exponential then gives the expression above; the source's general formula is Eq. (9), of which this is the ordered-phase case (Section 3 and Appendix 7.2).

## Remarks

- The condition that the fixed point and the fixed variance exist is where [[Bounded activation]] enters: without it the variance recursion need not have a fixed point, and the source says the framework does not apply to unbounded activations such as the rectifier (Section 6).
- The scale is a property of the correlation between two inputs. The analogous scale for the variance of one input stays finite at the transition for a hyperbolic tangent network, so it is the correlation that survives to arbitrary depth, not the magnitude of a single signal (Section 3).
- The statement is about the asymptotic rate. It does not say how many layers a finite network needs before the rate applies; the source measures the approach over depths of order a hundred (Figure 2).
