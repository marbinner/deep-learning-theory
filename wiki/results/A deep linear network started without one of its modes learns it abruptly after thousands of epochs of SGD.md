---
type: result
summary: "A linear network with three weight layers and an L2 penalty, started in a state without one of two modes, stays there for about 5,500 epochs of SGD and then learns it abruptly; from a random start both modes take about ten epochs."
rigor: empirical
provenance: published
source: "[[ersoy2026noise]]"
locator: "Section 3.1, Figure 1 and Appendix A"
assumes: ["[[Jointly Gaussian inputs and outputs with two correlated modes of similar strength]]", "[[Deep linear network (definition)]]", "[[Training starts from a checkpoint that lost modes under a stronger L2 penalty]]", "[[Squared loss]]", "[[L2 regularization (definition)]]", "[[Stochastic gradient descent (definition)]]", "[[Fixed finite width]]"]
about: ["[[Grokking]]", "[[Escape from minima under SGD]]"]
models: ["[[Deep linear network]]"]
supports: ["[[Grokking is an escape driven by SGD noise from a metastable state that the L2 penalty creates]]"]
review: draft
---

Train a [[Deep linear network (definition)|deep linear network]] with two hidden layers of width $10$ by SGD on the squared loss with an [[L2 regularization (definition)|L2 penalty]]. The data are [[Jointly Gaussian inputs and outputs with two correlated modes of similar strength|Gaussian, with two modes]] of strength $0.9$ and $0.8$.

- With $512$ training examples, a learning rate of $0.08$, batches of $64$ and a penalty of strength $0.32$, a random start learns both modes within about $10$ epochs. A start from [[Training starts from a checkpoint that lost modes under a stronger L2 penalty|a checkpoint]] that has only the strong mode stays there for about $5{,}500$ epochs, then learns the weak mode abruptly. A start without either mode learns the first after more than $7{,}000$ epochs, and both after more than $10{,}000$.
- With $25$ training examples, a learning rate of $0.1$ and a penalty of strength $0.0025$, a start with only the strong mode stays there for about $1{,}500$ epochs, with a test error above the training error. Then the test error falls sharply, to near the training error. Neither goes to zero, since the task is noisy.

The runs of the first experiment last $20{,}000$ epochs, and the source repeats each with $50$ seeds.

```quote
Observation: the model remains in the rank-1 state for $\tau\approx 5500$ epochs before abruptly escaping to rank-2 [...] the model holds in the rank-1 phase for ${\approx}1500$ epochs, then escapes to rank-2, and test error falls sharply to approach train error to within a small residual gap set by the irreducible noise of the stochastic task.
```

## Method

The checkpoints of the first experiment are trained to convergence with penalties of strength $0.361$ and $0.43$, which remove one mode and both. Training then goes on with the weaker penalty. For the second experiment the source does not give the penalty of the checkpoint. In the first experiment an escape is the epoch at which the test error falls below a level halfway between the plateau and the best value. In the second it is the epoch at which the second singular value of the network exceeds $10^{-3}$.

## Remarks

- In the first experiment the training error and the test error fall together, and there is no gap between them (Section 4.2). Only the second shows a gap that closes late.
- In neither experiment is the training set fitted before the jump, since a linear network cannot memorize noisy labels. It is a delay in learning a mode, for the training data and for new data alike.
- The strength of the penalty in the first experiment is $0.32$ in the text and in Appendix A, and $0.03$ in the caption of Figure 1.
- In the second experiment the stated batch size, $64$, exceeds the $25$ training examples, and the source does not say how the batches were drawn. How much noise drives this escape is therefore not clear.
