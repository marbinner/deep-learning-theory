---
type: concept
summary: "Training that explicitly seeks flat regions, and what it actually regularizes."
aliases: [SAM]
home: "[[Generalization]]"
prerequisites: ["[[Sharpness]]", "[[Flat minima]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Sharpness-aware minimization trains by minimizing the largest training loss over a neighbourhood of the parameters instead of the loss at the parameters themselves; the objective comes from a generalization bound that controls the test loss by the worst training loss in a neighbourhood plus a term that grows with the size of the parameters relative to the radius of the neighbourhood, and the reported benefit — lower test error on CIFAR, ImageNet and finetuning tasks, robustness to label noise on CIFAR-10 with a ResNet-32, and minima of lower Hessian curvature on a WideResNet40-10 trained without batch normalization — is empirical.

**Sharpness-aware minimization** (SAM) is the training procedure of [[foret2021sharpness]]: at every step it perturbs the parameters to the point of a neighbourhood where the training loss is largest, and takes the step against the gradient of the loss there, so that the parameters that are selected are ones whose whole neighbourhood has low loss. The procedure turns the idea of [[Flat minima]] — that solutions in wide basins generalize better — into an objective that can be optimized by a stochastic gradient method, and it does so from a generalization bound rather than from the hypothesis alone: the bound says that the test loss of a parameter vector is at most the maximum training loss over the ball of radius $\rho$ around it, plus a term that grows with the squared norm of the vector over the squared radius, through a function that is strictly increasing under technical conditions the source states on the test loss. The wiki's page on [[Sharpness]] states the objective and its gradient approximation, and the generalization bound that motivates it; this page says where the procedure comes from, what it has been shown to do, and what is not known about it.

## Intuition

Minimizing the training loss at the parameters alone can land on a minimum that is low at one point and rises quickly away from it; the procedure of [[foret2021sharpness]] seeks instead parameters whose entire neighbourhood has uniformly low training loss, which the paper describes as neighborhoods having both low loss and low curvature. The objective is a worst case over a ball: the largest training loss within radius $\rho$ of the parameters, with $\rho$ a hyperparameter, plus a quadratic penalty $\lambda \lVert \theta \rVert^2$ on the size of the parameters. The worst case is what ties the procedure to flatness: a point whose loss rises steeply in some direction has a high worst case in that direction's ball, so minimizing the worst case pushes the parameters away from such points, while the penalty keeps them from escaping to large parameters where the ball is cheap.

The worst case is not computed. The inner maximization is approximated by a first-order Taylor expansion of the loss around the current parameters, whose maximizer is the gradient rescaled to the radius $\rho$ of the ball; differentiating through that approximation and dropping the second-order terms gives a gradient that is just the gradient of the loss at the perturbed point. One update of the algorithm therefore costs two gradient computations — one to find the perturbed point, one for the step — which is why the paper calls the procedure scalable where the earlier sharpness penalties were not: those measures, the paper notes, are difficult to compute and differentiate through.

> [!example]
> In one dimension, with the training loss $\hat R(\theta) = \frac{1}{2}(\theta - 1)^2$ and the quadratic penalty dropped, the objective of the procedure is $\max_{|\delta| \le \rho} \frac{1}{2}(\theta + \delta - 1)^2 = \frac{1}{2}(\theta + \rho - 1)^2$ for $\theta \le 1$: the worst point of the ball is the one $\rho$ above $\theta$, so the objective is the loss at $\theta + \rho$, and minimizing it over $\theta \le 1$ gives $\theta = 1 - \rho$ — the parameters sit one radius below the minimum of the training loss, at a point whose loss is $\frac{1}{2}\rho^2$. For $\theta > 1$ the worst point is $\theta - \rho$ and the objective is $\frac{1}{2}(\theta - \rho - 1)^2$, minimized at $\theta = 1 + \rho$. This example is the page's own, worked out from the definition; it shows the direction of the shift, not the size of the effect in a trained network.

## The smallest model that shows it

The smallest setting in which the procedure can be seen at all is the one-dimensional quadratic above: a ball worst case shifts the minimizer away from the minimum of the training loss by about the radius of the ball, in the direction opposite the gradient at the minimum. This is a worked example of this page and not a result of a paper; the paper's own examples are trained networks, and its theory is a bound on one parameter vector rather than a statement about a training run, and its full form holds at a vector whose test loss a Gaussian perturbation does not decrease.

What a trained network does under the procedure is reported, not proved. [[foret2021sharpness]] compute the Hessian spectrum of a WideResNet40-10 trained on CIFAR-10 for 300 steps, with and without the procedure and without batch normalization, by the Lanczos algorithm, and report that the model trained with it converges to a minimum of lower curvature: the largest eigenvalue at convergence is about 1.0 with the procedure against about 24 without it, and the ratio of the largest to the fifth eigenvalue, which the paper cites as a proxy for sharpness, is reported up to 11.4 without the procedure against up to 2.6 with it. This is the paper's measurement on one architecture and one dataset; it says that the procedure finds minima of lower curvature, not that lower curvature is the cause of the lower test error.

## Formal statement

The objective is defined in its own note, with the passage of [[foret2021sharpness]] in which the source states it: the maximum of the training loss over a ball of radius $\rho$ in the $r$-norm, the gradient rescaled to the radius as the perturbation, and the two-step update that computes it.

![[Sharpness-aware minimization (definition)]]

The objective is taken from a generalization bound, stated in the source first informally and then as a PAC-Bayes bound in its appendix: for any neighbourhood radius, with high probability over the training sample, the test loss of a parameter vector is at most the maximum training loss over the ball of that radius around it, plus a term that grows with the squared norm of the vector over the squared radius; in the full form the growth runs through a strictly increasing function, under technical conditions the source states on the test loss.

![[A generalization bound bounds the test loss by the neighbourhood training loss]]

The bound is a property of a single parameter vector and the losses around it; it holds for any training sample from the distribution, and the paper makes no claim about how the vector was found. Its full form assumes that a Gaussian perturbation of the parameters does not decrease the test loss, a condition the paper expects to hold at the final solution but not for arbitrary parameters; the bound also does not by itself say that a smaller sharpness gives a smaller bound, since the ball maximum depends on the whole loss around the point and not only on its curvature.

The empirical findings of the paper are stated in their own notes. On CIFAR-10 and CIFAR-100, training WideResNet, Shake-Shake, PyramidNet, or PyramidNet with ShakeDrop regularization using the procedure lowers the test error in every setting of its Table 1, with and without advanced data augmentation, and reaches what the paper writes as a new state of the art on CIFAR-100.

![[Sharpness-aware minimization lowers the test error across CIFAR-10 and CIFAR-100]]

On ImageNet, the procedure lowers the top-1 test error of ResNets of 50, 101 and 152 layers at every epoch count tried, and keeps improving where the standard training overfits.

![[Sharpness-aware minimization improves ImageNet training of ResNets]]

On finetuning, EfficientNet-b7 and EfficientNet-L2 pretrained on ImageNet improve on every downstream dataset of the source, with new state-of-the-art scores on several.

![[Sharpness-aware minimization improves finetuning of EfficientNets on downstream datasets]]

With randomly flipped training labels on CIFAR-10, training a ResNet-32, the procedure reaches a test accuracy on the clean test set on par with methods built for noisy labels.

![[Sharpness-aware minimization is robust to label noise on CIFAR-10]]

Two further measurements of [[foret2021sharpness]] concern what the procedure finds rather than what it achieves. The first is the Hessian spectrum of the previous section: the minimum found with the procedure has a lower largest eigenvalue and a smaller ratio of the largest to the fifth eigenvalue than the one found without it. The second is the measure of sharpness the procedure's own updates compute when the maximization is done on a subset: the SAM update is computed per batch, or even independently on each accelerator, each of which maximizes over its own subset of the batch; the paper terms the associated measure $m$-sharpness, notes that not syncing the perturbations amplifies the performance of the procedure, and reports that smaller subsets tend to give better generalization, and that the measure correlates better with the actual generalization gap as the subset shrinks, on the two tasks it studied.

## Evidence and limits

- **What the theory covers.** The bound bounds the test loss of a parameter vector by the worst training loss in a ball around it plus a term that grows with the squared norm of the vector over the squared radius, through a strictly increasing function under technical conditions the source states on the test loss; it is a property of one vector, and says nothing about how the vector was found or about the training run. Its full form assumes that a Gaussian perturbation does not decrease the test loss, which the paper expects at the final solution but not for arbitrary parameters. The objective that the procedure minimizes replaces the bound's term by a quadratic penalty; the paper says the specific function of the bound is heavily influenced by the details of the proof.
- **What the experiments cover.** The findings are the paper's own runs, on the architectures and datasets of its tables: WideResNet, Shake-Shake, PyramidNet and PyramidNet with ShakeDrop regularization on CIFAR-10 and CIFAR-100, ResNets of three depths on ImageNet, two EfficientNets finetuned on nine datasets, and a ResNet-32 on CIFAR-10 with noisy labels. Each comparison holds the base recipe fixed and changes the optimizer setting; the paper does not prove that lower loss sharpness causes the improvements, and it states that the connection between sharpness and generalization is its motivation, not its result.
- **The approximation is one-sided.** The gradient of the exact objective depends on the Hessian through Hessian-vector products; the algorithm drops these terms. The paper reports that on the one example it tested, keeping them degraded performance — the updates stayed similar during the first half of training and diverged near convergence, and the model trained without them reached the lower test error — and leaves the reason to future work.
- **The radius matters and is tuned.** The perturbation radius $\rho$ is a hyperparameter, tuned per experiment in the paper's tables; the paper reports that at the untuned default of 0.05 the CIFAR and finetuning scores stay close to the tuned ones, and that the perturbation norm $r = 2$ gave the best accuracy on the one example it compared, against $r = \infty$ and against random perturbations of the same norm.
- **The measure of sharpness the bound suggests is not the one that predicts best.** The bound's sharpness term is the full-training-set ball maximum; the paper reports that on the two tasks it studied, the $m$-sharpness its own updates compute on a subset smaller than the training set correlates better with the actual generalization gap than the full-training-set measure suggested by the bound, which it attributes to future work rather than explains.
- **Sharpness is not a property of the function.** The objection of [[dinh2017sharp]] applies to what the procedure selects: a rectified-network minimum can be made arbitrarily sharp in the neighbourhood measure by rescaling its weights without changing the function it computes. The paper does not discuss this.
- **No theory of the training run.** Nothing in the source proves that the procedure converges to a flat minimum, that the flat minimum it finds generalizes better, or what the dynamics of the two-step update do; the paper's statements about the run are measurements. The connection between the procedure and the [[Edge of stability]] — whether the perturbed gradient changes the sharpness trajectory of [[Progressive sharpening]] — is not stated in the source and is not claimed here.

## Relation to other ideas

The procedure is the algorithmic face of [[Flat minima]]: the hypothesis that solutions in wide basins generalize better, which [[keskar2016large]] support empirically and [[dinh2017sharp]] object to on the ground that sharpness depends on the parametrization. The paper writes the right-hand side of its bound as three terms: the increase of the training loss over the ball of radius $\rho$ around the parameters, the training loss at the parameters, and the term in the size of the parameters; the objective of the procedure is the first two terms plus a quadratic penalty in place of the bound's last term, and it says that the first term captures the sharpness of the loss at the parameters by measuring how quickly the training loss can be increased by moving to a nearby parameter value. The paper contrasts this objective with the earlier sharpness measures on the ground that those measures are difficult to compute and differentiate through, while the procedure needs only two gradient computations per iteration; it does not compare the objective to any particular earlier measure.

The procedure sits beside the other ways of biasing training towards flat solutions. This page's own comparison: [[Implicit regularization of SGD]] is the hypothesis that the noise of stochastic gradient descent biases training towards flatter solutions on its own, and the procedure of this page makes the selection of flat minima explicit in the objective, at the cost of a second gradient computation per step; the source does not compare the two. The source discusses averaging the weights during training — Stochastic Weight Averaging, [[izmailov2018averaging]] — as another way of reaching flat minima that can generalize better, and contrasts it with the procedure, whose sharpness measures the source says are difficult to compute and differentiate through while the procedure needs only two gradient computations per iteration. The source names the concurrent work of [[sun2020exploring]], which focuses on resilience to random and adversarial corruption, as perhaps closest to it; the notion of all-layer margin of [[wei2020improved]], the source says, is closely related to the procedure, one perturbing the activations of a network and the other its weights, with some coupling between the two quantities.

The source does not discuss [[Mode connectivity]]: there is no statement in it relating the objective to connections between independently trained networks, and this page claims none.

What is open, as the source states it: why dropping the second-order terms helps; what the per-subset sharpness measure $m$-sharpness is measuring, since it predicts generalization better than the full-training-set measure the bound suggests; and whether the procedure can replace Mixup in the robust and semi-supervised methods that rely on it. The wiki holds no result that proves any of these.
