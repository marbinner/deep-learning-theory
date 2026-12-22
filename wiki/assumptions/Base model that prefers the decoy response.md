---
type: assumption
summary: "Training starts from a policy that gives the best response probability 1/6 and the slightly worse decoy 1/3, and spreads the other half evenly over the worthless responses."
axis: initialization
source: "[[huang2026theory]]"
locator: "Appendix C.2"
review: draft
---

Training starts from the base model $\mathbb{P}_{\mathrm{base}}$ with

$$\mathbb{P}_{\mathrm{base}}(1) = \frac{1}{6}, \qquad \mathbb{P}_{\mathrm{base}}(2) = \frac{1}{3}, \qquad \mathbb{P}_{\mathrm{base}}(z) = \frac{1}{2k} \ \text{ for } z \ge 3,$$

on the $k+2$ responses of [[one prompt with a near-optimal decoy response]]. The best response $1$ is given in one draw out of six, and the decoy $2$ twice as often.

```quote
The base model assigns twice as much probability to response $2$ as to the optimal response $1$, and divides the remaining probability equally among the zero-reward responses,
```

## Remarks

- The base model is good in the sense of the source: its [[response coverage of a policy|response coverage]] is $6$, whatever the accuracy $\varepsilon$ is.
- The worthless responses are many and each is rare. The half of the probability that they share is what the two good responses compete for.
