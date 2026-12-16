---
type: result
summary: Along the training of an AWD-LSTM on Penn Treebank and a ResNet20 on CIFAR-10, the estimated local smoothness rises with the gradient norm, most strongly in language modelling, which is what motivated the condition.
rigor: empirical
provenance: published
source: "[[zhang2020why]]"
locator: "Section 2.2, Figure 1, Section 5"
unreported: [data, target, initialization, objective, algorithm, regime]
about: ["[[Generalized smoothness]]"]
review: draft
---

Along two training runs, the local smoothness of the objective at the iterates and the norm of the gradient there are positively correlated: where the gradient is large the local smoothness is large. The correlation is strong in the default training of a three-layer AWD-LSTM on Penn Treebank, and in the default training of a ResNet20 on CIFAR-10 it does not appear; it appears when the models are trained with clipping and large learning rates, which the paper explains by the trajectory stably traversing non-smooth regions.

```quote
We observe strong positive correlation between function smoothness and gradient norm in language modeling experiments (Figure 1(a)). This observation leads us to propose the following smoothness condition that allows local smoothness to grow with function gradients.
```

> [!notation]
> - $\delta$ — the size of the displacement along $x_{k+1} - x_k$ at which the local smoothness is estimated.
> - $c$ — the multiple of the displacement $d$ at which the change of the gradient is measured; the estimate takes the largest of them.

## Method

The paper estimates the local smoothness at the iterates of the run, and not at random parameters. For the iterates $x_0, x_1, \dots$ of a training run and a displacement $\delta \in (0,1)$ along the direction the run itself takes, $d = x_{k+1} - x_k$, it takes

$$\hat L(x_k) = \max_{c \in \{\delta, 2\delta, \dots, 1\}} \frac{\lVert \nabla_\theta \mathcal{L}(x_k + c d) - \nabla_\theta \mathcal{L}(x_k) \rVert}{\lVert c d \rVert} ,$$

so the estimate is the largest ratio of the change of the gradient to the distance moved over that one direction, following the estimator that [[zhang2020why]] take from the batch-normalization study they cite. In the language-modelling run a snapshot is taken every five iterations of the first epoch and the two quantities are computed on ten per cent of the training data; the paper reports that this gives an accurate estimate of the values computed on all of it (its Figure 6). The model is a three-layer AWD-LSTM with hidden size 1150 and embedding size 400, trained for 500 epochs with clipped stochastic gradient descent, a clip value of $0.25$ and a learning rate of $30$. The image-classification run is a ResNet20 on CIFAR-10 trained with stochastic gradient descent with momentum, learning rate $0.1$, momentum $0.9$ and weight decay $5\times 10^{-4}$ for 200 epochs, together with runs at other learning rates and with clipping.

The scatter plots of the two quantities against each other are on a logarithmic scale, and the paper reports them for the default training of each task and for several other settings of the learning rate and of the clipping.

## Remarks

- This is a measurement, not a theorem: the paper reports a correlation along one trajectory of each of two runs, and does not prove that the objective of a trained network meets the condition it proposes. Its Remark 1 says as much, that a positive correlation between the two norms would suffice and that the linear relation of [[Curvature growing at most linearly with the gradient norm]] is taken "for simplicity of exposition".
- The estimate is of the variation of the gradient along one direction, the one the run takes, and not a bound over a ball; the paper says it follows from the descent inequality that only the gradient's variation between $x_k$ and $x_{k+1}$ matters.
- The direction of the claim is one way. The paper measures that the local smoothness is large where the gradient is large; it does not show that a large gradient is what makes the objective curved, and its own account of the correlation, the shared factors in the gradient and the Hessian of a deep linear network with quadratic loss, is offered as a conjecture (its Section 2.3).
- The wiki's reading of the setting: the two runs are the whole evidence, so no condition is claimed on the data, the target, the initialization, the objective or the algorithm, and none on the regime; each of the two runs is one setup of its own and the finding says nothing about a third.
- The condition the measurement motivates is [[Curvature growing at most linearly with the gradient norm]], and the page [[Generalized smoothness]] sets out what is proved under it.
