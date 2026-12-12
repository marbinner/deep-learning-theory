---
type: definition
kind: procedure
family: regularizer
summary: "A training procedure that adds to the loss of a network the mean squared Frobenius norm of its input-output Jacobian at the training inputs, scaled by a hyperparameter, to make the prediction stable against perturbations of the input."
axis: objective
source: "[[hoffman2019robust]]"
locator: "Section 2.2, Eqs. (3) and (5)"
penalizes: "the mean squared Frobenius norm of the input-output Jacobian of the network at the training inputs, averaged over the minibatch"
stochastic: no
review: draft
---

**Jacobian regularization** is a training procedure that adds to the loss of a network the mean squared Frobenius norm of its [[Input-output Jacobian]] at the training inputs. A network with parameters $\theta$ is trained on a minibatch of $B$ labelled examples $(x_i, y_i)$; the source adds to the bare loss — the supervised loss on the minibatch, plus any other regularizer of the parameters — the term

$$\frac{\lambda_{\mathrm{JR}}}{2}\,\frac{1}{B}\sum_{i=1}^{B} \lVert J(x_i) \rVert_{\mathrm{F}}^2,$$

so that the joint loss that training minimizes is

$$\mathcal{L}_{\mathrm{joint}}(\theta) = \mathcal{L}_{\mathrm{bare}}(\theta) + \frac{\lambda_{\mathrm{JR}}}{2}\left[\frac{1}{B}\sum_{i=1}^{B} \lVert J(x_i) \rVert_{\mathrm{F}}^2\right],$$

where $J(x_i)$ is the [[Input-output Jacobian]] at the input $x_i$, $\lVert \cdot \rVert_{\mathrm{F}}$ is the Frobenius norm, and $\lambda_{\mathrm{JR}}$ is a hyperparameter that sets the relative importance of the penalty. The source motivates the penalty by the first-order expansion of the prediction around an input: the shift of the output under a small perturbation of the input is governed by the Jacobian, so making the squared Frobenius norm of the Jacobian small makes the prediction stable against perturbations of the input; for linear models the penalty reduces exactly to L2 regularization, which increases classification margins, and for nonlinear models it does not equate to L2 regularization. The penalty of Eq. (5) draws no random numbers; the source's practical algorithm estimates the squared Frobenius norm with random projections (Section 2.3).

```quote
From Equation ( 1 ), it is straightforward to see that the larger the components of the Jacobian are, the more unstable the model prediction is with respect to input perturbations. A natural way to reduce this instability then is to decrease the magnitude for each component of the Jacobian matrix, which can be realized by minimizing the square of the Frobenius norm of the input-output Jacobian, [...] The Jacobian regularizer in Equation ( 3 ) can be combined with any loss objective used for training parameterized models. [...] To integrate our Jacobian regularizer into training, one instead optimizes the following joint loss [...] where $ \lambda_{\mathrm{JR}} $ is a hyperparameter that determines the relative importance of the Jacobian regularizer. By minimizing this joint loss with sufficient training data and a properly chosen $ \lambda_{\mathrm{JR}} $, we expect models to learn both correctly and robustly.
```

> [!notation]
> - $\lambda_{\mathrm{JR}}$ — the strength of the Jacobian regularization: the hyperparameter that sets the relative importance of the penalty in the joint loss.
> - $\mathcal{L}_{\mathrm{bare}}$ — the bare loss of the source: the supervised loss on the minibatch, plus any other regularizer of the parameters.
> - $\mathcal{L}_{\mathrm{joint}}$ — the joint loss: the bare loss plus the Jacobian regularization term.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The source writes the minibatch as `\mathcal{B}`, its examples as `\bm{x}^{\alpha}, \bm{y}^{\alpha}` and their number as `|\mathcal{B}|`; this wiki reserves `$\mathcal{B}$` for the squared bias of a risk ([[Notation for losses and risks]]) and `$B$` for the batch size ([[Notation for training]]), so this note writes a minibatch of $B$ examples $(x_i, y_i)$, as [[Stochastic gradient descent (definition)]] does. The source writes the parameters `\bm{\theta}`, the inputs `\bm{x}` and the Jacobian `J`; this note writes them `$\theta$`, `$x$` and `$J$`, the symbols of [[Notation for data and models]] and of [[Input-output Jacobian]].
- The source distinguishes the penalty from L2 regularization: for linear models the Jacobian penalty reduces exactly to L2 regularization, which increases classification margins, but for nonlinear models it does not equate to L2 regularization, and the source expects the two schemes to affect models differently (Section 2.2). To illustrate the difference on an MNIST digit classifier, the source shows a cross section of the decision cells through a randomly chosen test sample: the cells of a network trained without the penalty are rugged, training with L2 regularization smooths them but "does not necessarily ensure large cells", and the penalty "pushes boundaries outwards and embiggens decision cells" (Section 2.2, Figure 1; the same comparison at other test samples is in Appendix A, Figure S1).
- The source credits Jacobian regularization as formulated herein to Gu and Rigazio (2014), who proposed it against adversarial attacks but did not implement it because of a computational concern, penalizing instead layer-wise Jacobians; it names double backpropagation of Drucker and LeCun (1991, 1992) as the earliest attempt to penalize large derivatives with respect to the input, and says Sokolić et al. (2017) implemented the full penalty with a cost that scales linearly with the number of output classes (Section 4). This note cites only [[hoffman2019robust]], the source it opened; the papers the source names are not cited here.
- The penalty is not the same as [[Jacobian regularization of an equilibrium layer]], which penalizes the squared Frobenius norm of the layer Jacobian at the equilibrium of a [[Deep equilibrium model]] with a Gaussian probe vector, to stabilize the fixed-point solve of that model; Jacobian regularization penalizes the input-output Jacobian at the training inputs of an ordinary network.
- The property `stochastic` is `no`: the penalty of Eq. (5) is evaluated at the training inputs and draws no random numbers. The algorithm of Section 2.3 estimates the squared Frobenius norm with random projections, but that is an approximation of the same penalty, and the source reports the difference between the exact penalty and the estimate as negligible (Figure 2).
- No figure of this wiki plots an input-output Jacobian norm or a Jacobian regularization term, so the page shows no figure.