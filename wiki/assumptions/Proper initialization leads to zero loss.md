---
type: assumption
aliases: [Proper initialization reaches a global minimum, Proper initialization]
summary: Training starts from a proper weight initialization and, when there are enough parameters, gradient descent leads to zero training loss.
axis: initialization
source: "[[geiger2019jamming]]"
locator: "Section III"
review: draft
---

Training starts from a proper weight initialization, and for a fixed number of training examples $P$, if the number of parameters $N$ is sufficiently large then gradient descent with a proper initialization leads to zero training loss; if $N$ is very small, the loss after training stays positive. The exact location of the transition depends mildly on the dynamics, as it does for the jamming of repulsive particles.

```quote
Constraints on the stability of minima: Let us suppose (and justify later) that for a fixed number of data $P$, if $N$ is sufficiently large then gradient descent with proper weights initialization leads to ${\cal L}=0$, whereas if $N$ is very small after training ${\cal L}>0$.
```

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.
> - $P$ — the number of training examples.

## Remarks

The source justifies the assumption empirically rather than proving it: with proper initialization the network keeps its output sensitive to all its weights during training, so the effective number of degrees of freedom equals the number of parameters for the rectangular fully connected networks studied. The assumption rules out initializations that stop propagating the signal, where the network would behave as if it had one effective degree of freedom however many parameters it had.
