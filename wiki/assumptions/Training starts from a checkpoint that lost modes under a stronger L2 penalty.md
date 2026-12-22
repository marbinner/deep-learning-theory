---
type: assumption
summary: "The weights start from a checkpoint that was trained to convergence with an L2 penalty strong enough to remove one or more modes of the network, and training goes on with a weaker penalty."
axis: initialization
source: "[[ersoy2026noise]]"
locator: "Section 3.1 and Appendix A"
review: draft
---

A network is first trained to convergence with an L2 penalty so strong that its end-to-end map keeps fewer modes than the task has. Its weights are the starting point of the run that is measured, in which the penalty is weaker and all modes can be learned.

```quote
model initialised from a checkpoint trained to convergence at $\beta=0.361>\beta_{c}^{(1)}=0.360$, placing the end-to-end weight matrix in the rank-1 phase; training then continued at $\beta=0.32$ for $2\times 10^{4}$ epochs.
```

## Remarks

The source calls such a start a trap. With a penalty of $0.361$ the checkpoint keeps one of two modes, and with $0.43$ it keeps none.
