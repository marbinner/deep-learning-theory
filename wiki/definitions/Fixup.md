---
type: definition
kind: object
family: initialization
summary: An initialization that rescales the weight layers of the residual branches by a power of the number of branches and sets the last weight layer of each branch to zero, so that deep residual networks train without normalization.
aliases: [Fixup initialization, Fixed-update initialization]
axis: initialization
source: "[[zhang2019fixup]]"
locator: "Section 3, Rules 1-3"
distribution:
variance-scaling:
depth-scaled: yes
review: draft
---

**Fixup**, or **fixed-update initialization**, is an initialization of a residual network in which the weight layers inside the residual branches are a standard initialization rescaled by a power of the number of branches, so that one stochastic gradient step of size $\eta$, for a small $\eta$, changes the network function by a quantity that is both $O(\eta)$ and $\Omega(\eta)$, however many branches the network has. A residual network with $N$ residual branches and $q$ weight layers in a branch is initialized as follows: the weight matrices of the layers inside each branch are multiplied by $N^{-\frac{1}{2q-2}}$, the last weight layer of each branch and the classification layer are set to zero, every other layer keeps a standard initialization, and each branch gets one scalar multiplier initialized at one while every convolution, linear layer and element-wise activation gets one scalar bias initialized at zero. The scaling is what makes the update to the network function independent of the depth; the source says that using it alone is sufficient and necessary for training very deep residual networks, and that the biases and multipliers make the training match a network with normalization.

```quote
Equation 5 suggests new methods to initialize a residual branch through rescaling the standard initialization of i-th layer in a residual branch by its corresponding scalar $a_{i}$. For example, we could set $\forall i\in[m],a_{i}=L^{-\frac{1}{2m-2}}$. Alternatively, we could start the residual branch as a zero function by setting $a_{m}=0$ and $\forall i\in[m-1],a_{i}=L^{-\frac{1}{2m-2}}$. In the second option, the residual branch does not need to “unlearn” its potentially bad random initial state, which can be beneficial for learning. Therefore, we use the latter option in our experiments, unless otherwise specified.
```

> [!notation]
> - $N$ — the number of residual branches in the residual network.
> - $q$ — the number of weight layers in one residual branch.

## Remarks

- The source writes `L` for the number of residual branches and `m` for the number of weight layers in one branch. The wiki's $L$ is the depth and its $m$ the width, so this note writes $N$ and $q$. The source's `a_i` is the factor by which it scales the weights of the layers of a branch; at the scale the source uses in its experiments it is $N^{-\frac{1}{2q-2}}$.
- The scale $N^{-\frac{1}{2q-2}}$ is not the only one that meets the condition of the source's Theorem 4: any product of the branch's scales except the smallest, times its input, of order $1/\sqrt{N}$ will do. The choice that the source uses zeroes the last layer as well, which starts the branch as the zero function rather than as a random function that training has to undo.
- The source gives no base distribution: it says every other layer uses "a standard method (e.g., He et al. (2015))" and scales only the weight layers inside the residual branches, so the entry leaves `distribution` empty. The variance that it divides is the depth's, not a width, so it leaves `variance-scaling` empty too and records the depth dependence in `depth-scaled`.
- The source states the rule in three numbered steps in Section 3, which the arXiv rendering of the paper sets as an algorithm box. Step 1 sets the classification layer and the last layer of each branch to zero, step 2 scales the weight layers inside the branches, and step 3 adds the multiplier and the bias.
- Fixup computes no statistics of the activations or of the weights, at initialization or during training, so the source says it is not a normalization method (Section 5).