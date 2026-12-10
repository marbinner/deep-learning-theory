---
type: assumption
summary: "The teacher's weights and the student's are both drawn i.i.d. from a binary (Rademacher) prior on the same known distribution: the Bayes-optimal setting of the committee machine with binary weights."
axis: target
source: "[[aubin2019committee]]"
locator: "Section 4.1, Figure 2 (right panel)"
review: draft
---

The teacher-student setting of [[Teacher committee machine on Gaussian inputs]] with one change: the prior $P_0$ from which the teacher's weight vectors are drawn i.i.d. is the binary (Rademacher) distribution, and the student's weights are drawn from the same known prior. The inputs are [[isotropic Gaussian covariates|isotropic Gaussian]] as there, and the student is told the number of hidden units $K$ and the prior $P_0$.

```quote
In Fig. 2 we plot the optimal generalization error as a function of the sample complexity $\alpha=m/n$. In the left panel the weights are Gaussian (for both the teacher and the student), while in the right panel they are binary/Rademacher.
```

## Remarks

- The prior sits on the weights of both the teacher and the student: the posterior of equation (5) of the source puts $P_0$ on the student's weights, and the student knows $P_0$; the right panel of Figure 2 of the source computes the Bayes-optimal error and the state evolution of AMP with binary/Rademacher weights for both.
- This is one of the two priors the source computes; the other is the Gaussian one, [[Teacher committee machine on Gaussian inputs]]. A result that holds under either prior names both.