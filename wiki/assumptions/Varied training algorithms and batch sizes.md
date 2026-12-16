---
type: assumption
summary: The trained networks come from a grid that varies the optimizer, learning rate, mini-batch size and initialization.
axis: [algorithm, initialization]
source: "[[petzka2021relative]]"
locator: "Appendix C.2"
review: draft
---

The empirical comparison collects local minima of LeNet5 on CIFAR-10 across a grid of training setups: the optimizer is one of SGD, Adam and RMSProp, the mini-batch size is one of $\{64, 128, 256, 512, 1024\}$, the learning rate is one of $\{0.0001, 0.02, 0.05\}$, and ten randomly initialized training rounds are run for each setup. Only combinations that converge are kept.

```quote
We vary the mini batch size in ${64,128,256,512,1024}$, and the learning rate in ${0.0001,0.02,0.05}$, running $10$ randomly initialized training rounds for each setup. We use SGD, ADAM, and RMSProp as optimizers. We only use combinations that lead to convergence.
```
