---
type: definition
kind: procedure
family: regularizer
summary: "A data augmentation that trains on convex combinations of pairs of training examples and of their labels, with the mixing weight drawn from a beta distribution."
axis: [data, target]
source: "[[zhang2018mixup]]"
locator: "Section 2, the vicinal distribution of mixup"
penalizes: "The training inputs and their labels: an example is replaced by a convex combination of two examples drawn at random from the training sample, and its one-hot label by the same convex combination of the two labels."
stochastic: yes
review: draft
---

**Mixup** is a data augmentation that trains the network on virtual examples drawn from a vicinal distribution: the virtual example is a convex combination of two examples drawn at random from the training sample, and its label is the same convex combination of the two one-hot labels. With $(x_i, y_i)$ and $(x_j, y_j)$ two examples drawn at random from the training sample, and $r$ the mixing weight, the virtual example and its label are

$$\tilde x = r\,x_i + (1-r)\,x_j, \qquad \tilde y = r\,y_i + (1-r)\,y_j,$$

where $y_i$ is the one-hot encoding of the class of $x_i$, so that $\tilde y$ mixes the two classes in the same proportion in which $\tilde x$ mixes the two inputs, and $r$ is drawn from the beta distribution $\mathrm{Beta}(\alpha,\alpha)$ with $\alpha \in (0,\infty)$. The source states that the parameter $\alpha$ controls the strength of the interpolation between the two examples, and that the procedure recovers [[Empirical risk minimization|empirical risk minimization]] as $\alpha \to 0$.

```quote
The contribution of this paper is to propose a generic vicinal distribution, called mixup: [...] where $\lambda\sim\text{Beta}(\alpha,\alpha)$, for $\alpha\in(0,\infty)$. In a nutshell, sampling from the mixup vicinal distribution produces virtual feature-target vectors

$\displaystyle\tilde{x}$
$\displaystyle=\lambda x_{i}+(1-\lambda)x_{j},$

$\displaystyle\tilde{y}$
$\displaystyle=\lambda y_{i}+(1-\lambda)y_{j},$

where $(x_{i},y_{i})$ and $(x_{j},y_{j})$ are two feature-target vectors drawn at random from the training data, and $\lambda\in[0,1]$. The mixup hyper-parameter $\alpha$ controls the strength of interpolation between feature-target pairs, recovering the ERM principle as $\alpha\to 0$.
```

> [!notation]
> - $\tilde x$ — the virtual input: the convex combination of two training inputs.
> - $\tilde y$ — the virtual label: the same convex combination of the two one-hot labels.
> - $r$ — the mixing weight, drawn from a beta distribution; the source writes it `λ`.
> - $\alpha$ — the parameter of the beta distribution from which the mixing weight is drawn.
> - $\mathrm{Beta}(\alpha,\alpha)$ — the beta distribution on the interval from $0$ to $1$ with both parameters equal to $\alpha$.

## Remarks

- The source writes the mixing weight as `λ`; this note writes $r$, because $\lambda$ is the wiki's symbol for the strength of a penalty. [[CutMix]] uses the same letter for the same weight.
- The implementation in the source draws one minibatch, shuffles it, and mixes the minibatch with the shuffled copy of itself; the paper reports that this works as well as mixing two independently loaded minibatches and reduces the I/O requirements (Section 2).
- The source reports that convex combinations of three or more examples, with weights drawn from a Dirichlet distribution, give no further gain and cost more to compute, and that interpolating only between examples of the same class does not give the gains of mixup (Section 2).
- The experiments apply the interpolation to the inputs. The ablation on CIFAR-10 also interpolates the learned representations before each residual block and before the classifier, and reports that, among the input interpolation methods, mixing random pairs from all classes has the strongest regularization effect (Section 3.8, Table 5).
