---
type: definition
kind: object
family: initialization
summary: The initialization of a [[Recurrent network (definition)|recurrent network]] whose recurrent weight matrix starts at the identity and whose biases are zero, for a network of rectified linear units.
aliases: [IRNN initialization, iRNN initialization]
axis: initialization
source: "[[le2015simple]]"
locator: "Section 2"
distribution: identity
variance-scaling:
depth-scaled:
architectures: ["[[Recurrent networks]]"]
review: draft
---

**Identity initialization** starts a [[Recurrent network (definition)|recurrent network]] with the recurrent weight matrix at the identity matrix and the biases at zero,

$$A_0 = I, \qquad b_0 = 0,$$

so that the state update of the recurrence $h_\tau = \varphi(A h_{\tau-1} + U x_\tau + b)$ reads

$$h_\tau = \varphi(h_{\tau-1} + U x_\tau)$$

at the start of training: the previous state is copied forward, the current input is added to it, and every negative entry of the result is replaced by zero by the activation $\varphi$. The paper names a network of [[ReLU]] units trained with this initialization an IRNN, and reports that in the absence of input such a network stays in the same state indefinitely, because the identity keeps the state unchanged at every step.

```quote
We initialize the recurrent weight matrix to be the identity matrix and biases to be zero. This means that each new hidden state vector is obtained by simply copying the previous hidden vector then adding on the effect of the current inputs and replacing all negative states by zero. In the absence of input, an RNN that is composed of ReLUs and initialized with the identity matrix (which we call an IRNN) just stays in the same state indefinitely.
```

> [!notation]
> - $A_0$ — the recurrent weight matrix at initialization; $A$ alone is its value during training.
> - $b_0$ — the bias at initialization; $b$ alone is its value during training.

## Remarks

- The source gives the initialization in prose and names the parameters only as "the recurrent weight matrix" and "biases": it writes no equation for the network it trains. The formulas above are written in this wiki's notation for the recurrence of [[Recurrent network (definition)]], where $A$ is the recurrent weight matrix, $b$ the bias, $U$ the input weight matrix, $x_\tau$ the input at step $\tau$ and $h_\tau$ the state after it.
- The two properties the source draws from the initialization are properties of the network and not of an ensemble of random matrices. The first is the state being copied at every step, which the quote above states. The second is, in the sentence after it: "when the error derivatives for the hidden units are backpropagated through time they remain constant provided no extra error-derivatives are added" (Section 2). The source compares that with an LSTM whose forget gates are set to no decay and says it makes very long-range dependencies easy to learn; it states both as properties of the architecture, and gives no derivation of either.
- The initialization is not a distribution over a random ensemble: the recurrent matrix is not drawn at all. The non-recurrent weights are: the source draws the entries of a random matrix with mean zero and standard deviation $0.001$ for them in its experiments (Section 4), and its language modelling and speech models have several stacked recurrent layers.
- The source scales the identity by $0.01$ where it says the tasks "only require a short term memory of the inputs" (Sections 3 and 4.4), and calls those networks iRNNs, reporting that "initialization with the full identity is suboptimal when long range effects are not needed" and that there the full identity led to slow convergence, worse results and sometimes divergence during training (Section 4.4). It also states, for tasks with less long-range dependence, that "scaling the identity matrix by a small scalar is an effective mechanism to forget long range effects" (Section 2). The source gives no scale as a rule of the initialization, so this note's `distribution` records `identity` for the identity and for its scaled form.
- The source mentions Saxe et al.'s use of orthogonal matrices as initialization in deep networks as a related line of work (Section 2) and does not derive its initialization from it. This wiki's [[Orthogonal initialization]] is a different note: it draws each layer's weight matrix from the uniform distribution over scaled orthogonal matrices, an ensemble of random matrices, while the identity is one matrix and not an ensemble; that comparison is the wiki's and not the source's.
- [[Identity initialization at vanishing scale]] is a different note: it is a condition under which a statement about [[Matrix factorization regression]] is made, about the limit as the multiple of the identity that the factors start at goes to zero, and it is not this entry.
- Two entries of this family share the name without being variants of each other: [[SkipInit]] and [[ReZero]] both start a residual block at the identity, which is a statement about the composition of the layers of a feed-forward network and not about a recurrent matrix.
