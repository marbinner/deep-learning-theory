---
type: concept
summary: "Sudden rises of the loss in large-scale training, their causes and remedies."
home: "[[Training dynamics]]"
prerequisites: ["[[Edge of stability]]", "[[Sharpness (definition)]]", "[[Adam]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]", "[[Multilayer perceptron]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A loss spike is a sudden rise of the training loss. Some spikes recover, and they come with the instability that keeps full-batch gradient descent and Adam at the curvature at which their step is still stable; others do not recover: in the bfloat16 runs of [[dangelo2024why]] they end the run unless weight decay or a smaller learning rate prevents it.

**A loss spike** is a sudden, quick rise of the training loss. It is one of the ways a training run goes wrong, and it is the most visible one: the loss can rise sharply and then fall back, or it can rise and stay high. The two cases are different problems. A spike that recovers is the visible side of the instability that keeps a run at the [[Edge of stability|edge of stability]], and the papers that study it report why the loss rises and that it comes back. A spike that does not recover is a [[Training divergence|divergence]]: the run is spoilt, and what matters is which hyperparameter prevents it. This page keeps the two apart, and keeps both apart from the slow divergence of a run whose loss grows over many steps without a spike.

The subject matters because the runs that are expensive enough to need a theory are also the runs in which a spike is costly, and because the remedies are cheap and already in use: [[Weight decay]], a smaller learning rate, a warm-up, the normalization of queries and keys in attention, and the z-loss on the output logits. What the sources establish is uneven. [[lewkowycz2020large]] proves the catapult in a solvable one-hidden-layer linear model, and [[cohen2021gradient]] observes a loss spike and its recovery in small networks; the failure of a run in reduced precision is observed at one scale, and its numerical cause is not identified.

```widget
id: edge-of-stability-sharpness
caption: The sharpness and the training loss of a small tanh network trained by full-batch gradient descent at three learning rates: a simulation of one network, not the experiments of a paper. The loss is the highest over each stretch of four units of training time, so that a rise of a few steps is not hidden. At the two larger learning rates the sharpness rises to about two over the learning rate and stays there, the edge of stability of [[Full-batch gradient descent reaches the edge of stability]].
```

## Intuition

Take the step of [[Gradient descent (definition)|gradient descent]] on a quadratic with curvature $\lambda$ along one direction. The error along that direction is multiplied at each step by $1 - \eta\lambda$, so it shrinks when $\eta\lambda < 2$ and grows when $\eta\lambda > 2$ ([[Gradient descent diverges on a quadratic above the stability threshold]]). The number $2/\eta$ is the stability threshold of the step, and the [[Sharpness (definition)|sharpness]] is the largest curvature of the loss. A run whose sharpness is below $2/\eta$ has every direction contracting, and its loss falls.

A neural network is not a quadratic, and that is where the spike comes from. Training tends to raise the sharpness: [[cohen2021gradient]] reports that it has an overwhelming tendency to rise, which the paper calls [[Progressive sharpening|progressive sharpening]], until it reaches $2/\eta$. Once it is above, the iterates oscillate with ever-increasing magnitude along the top eigenvector, and the train loss spikes. But gradient descent does not diverge: the paper reports that it is restrained from raising the sharpness further, that the sharpness hovers at $2/\eta$, and that the loss continues to decrease, non-monotonically. The loss spike is brief: the paper plots 1,000 iterations after the sharpness crosses $2/\eta$, and after the spike the loss continues to decrease. The [[Catapult mechanism]] is a solvable case of a spike that recovers: a learning rate between $2/\lambda_0$ and $4/\lambda_0$, where $\lambda_0$ is the curvature at initialization, makes the loss rise while the curvature falls, and training then converges.

Under an adaptive optimizer the same tension is resolved differently. [[Adam]] divides each coordinate of the gradient by the square root of a running average of its square, and the quantity whose threshold matters is the [[Sharpness (definition)|preconditioned sharpness]], the largest eigenvalue of the Hessian after the preconditioner is applied. [[cohen2022adaptive]] reports that it equilibrates at the threshold of preconditioned momentum, which is $38/\eta$ for a first-moment decay of 0.9. When it crosses, the iterates oscillate explosively, the loss spikes, and the large gradients raise the second moment, which raises the preconditioner and brings the preconditioned sharpness back below the threshold. The paper describes the spike as the mechanism by which the optimizer stays at its threshold.

The second kind of spike has no such recovery. [[dangelo2024why]] trains a GPT-2 model of 124M parameters in bfloat16 and reports that at learning rate 0.001 the runs without weight decay diverge late in training for every seed, that the model does not recover, and that the same runs in float32 are stable. The loss rises and stays high, and the run is worse than one that never rose. The paper reports that the divergence is prevented by weight decay, and also by a smaller learning rate, which trains more slowly and ends at a worse loss.

Not every instability is a spike. [[wortsman2023small]] reproduces at small scale two instabilities that were reported in large Transformers, and says that it studies the ones that lead to slow divergence rather than the fast spikes: the attention logits grow over many steps until the loss diverges, and the output logits drift away from the log probabilities towards the end of training. Neither is a fast spike.

## The smallest model that shows it

A model in which a spike and its recovery can be followed exactly is the one-hidden-layer linear network of [[lewkowycz2020large]]: $n$ linear hidden units with no bias, the output $f$ on a single training input, the squared loss, full-batch gradient descent at a fixed step size, and every weight drawn from the standard normal distribution. The curvature at initialization is $\lambda_0$, and the whole dynamics close in two quantities, the output and the top kernel eigenvalue. The result is a loss spike with a proof.

![[The curvature of the one-sample linear network falls during the catapult phase]]

Read the three phases against the two kinds of spike. Below $2/\lambda_0$ nothing rises: the curvature is constant and the loss falls monotonically. Between $2/\lambda_0$ and $4/\lambda_0$ the output grows for about $\log n$ steps while the curvature falls, and once the curvature is below $2/\eta$ the loss falls again: a spike that recovers, in a model with an exact solution. Above $4/\lambda_0$ the curvature receives positive updates, the loss and the curvature both grow, and the run diverges: a spike that does not recover.

The contrast with a quadratic is the point of the model. On a quadratic the curvature is fixed, so a step above the threshold has nothing to bring it back: the error grows geometrically and the run diverges ([[Gradient descent diverges on a quadratic above the stability threshold]]). The recovery is possible because the curvature moves in response to the growing output. The solvable model is linear and has one hidden layer; the deep networks of [[cohen2021gradient]] and [[cohen2022adaptive]] are where the same picture is observed rather than proved.

## Formal statement

The vocabulary of the page is fixed by two definitions.

![[Loss spike]]

![[Training divergence]]

The recovering spike of full-batch gradient descent is the empirical finding of [[cohen2021gradient]]:

![[Full-batch gradient descent reaches the edge of stability]]

Under an adaptive optimizer the spike is the cycle by which the optimizer stays at its own threshold. The finding is stated for full-batch Adam on a fully connected network, and the paper reports the same equilibration for eight other adaptive optimizers and, more weakly, in the minibatch setting.

![[Full-batch Adam resolves an overshoot of the preconditioned sharpness with a loss spike]]

The spike that does not recover is the one the page's remedies are about. The source reports it for a GPT-2 model in bfloat16, and reports that weight decay prevents it:

![[Weight decay prevents late-training divergence in low-precision language model training]]

The last statement is the slow divergence that is not a spike, included so that the two are not confused. It is the instability of the attention logits, which grows over training until the run diverges, and which qk-layernorm mitigates by raising the learning rate at which the run diverges:

![[Attention logit growth diverges Transformer training at high learning rates]]

## Evidence and limits

The evidence is of three kinds, and they do not reach equally far.

- **Proved.** Only the spike of the solvable model is proved: the one-hidden-layer linear network of [[lewkowycz2020large]], in a large-width limit in which the number of steps grows like $\log n$. Nothing on this page is proved for a nonlinear network, and nothing is proved about the height or the duration of a spike in one.
- **Observed, in small networks.** [[cohen2021gradient]] reports the edge of stability and the non-monotonic loss for fully connected, convolutional, residual and transformer networks on image classification, language modelling and synthetic regression, with full-batch gradient descent. [[cohen2022adaptive]] reports the adaptive edge of stability for a fully connected network, a convolutional network and Wide ResNets on CIFAR-10 and CIFAR-100, and for a ResNet-50 on ImageNet and transformers on translation in the minibatch setting.
- **Observed, at scale.** [[wortsman2023small]] trains Transformers up to 4.8B parameters on C4, and [[dangelo2024why]] trains a GPT-2 model of 124M parameters on OpenWebText. [[dangelo2024why]] says of its own experiments that they are not at the scale of the largest language models, and that it does not conduct truly large-scale experiments.

The limits of each statement are stated with it, and three are worth repeating here.

- **The bfloat16 divergence has no identified cause.** [[dangelo2024why]] reports that the same runs are stable in float32 and diverge in bfloat16, and that weight decay or a smaller learning rate prevents it. It does not say which numerical mechanism turns the stable run into a diverging one, and it reports the effect for one architecture, one corpus and one context length.
- **The spike of Adam has no closed model.** [[cohen2022adaptive]] describes the cycle and illustrates it by zooming into 200 steps, and reports that the way an overshoot is resolved depends on the learning rate: at a small rate the preconditioner rises, at a large rate the sharpness itself falls. It does not give a formula for the period or the height of the spike.
- **The fast spikes and the slow divergence are different findings.** [[wortsman2023small]] says explicitly that it studies instabilities that lead to slow divergence and not loss spikes, and points to the edge of stability for an account of the latter. The page does not treat the two as one phenomenon.

The remedies are as uneven as the findings. Weight decay is reported to prevent the late divergence of [[dangelo2024why]]; qk-layernorm is reported to mitigate the attention logit divergence of [[wortsman2023small]] and to raise the learning rate at which a model diverges; the z-loss and a longer warm-up are reported by the same paper to mitigate the output logit divergence and to reduce the sensitivity of the final loss to the learning rate, but neither is a statement of this page. The bfloat16 runs of [[dangelo2024why]] use gradient clipping at a global norm of one and still diverge; the source does not test clipping without it.

The figure is a simulation of one small tanh network, not a reproduction of any experiment of the papers. It shows the sharpness settling at two over the learning rate and the loss plotted so that a short rise is visible; it is not evidence for the size or the frequency of a spike in a large run.

## Relation to other ideas

- **[[Edge of stability]], [[Progressive sharpening]] and [[Self-stabilization]].** The recovering spike is the visible part of this picture: the sharpness rises until it reaches $2/\eta$, the loss rises while it is above, and the sharpness is restrained at the threshold. The page takes the sharpness and its threshold from [[cohen2021gradient]] and states the empirical finding as its own note.
- **[[Catapult mechanism]].** The catapult is the solvable case of a spike that recovers: a learning rate between $2/\lambda_0$ and $4/\lambda_0$ makes the loss rise while the curvature falls, and the run converges to a flatter minimum. The theorem embedded above is its exact analysis; the concept page has the empirical counterpart in deep ReLU networks.
- **[[Weight decay]].** In the over-training regime of [[dangelo2024why]] weight decay changes the noise of SGD and the implicit regularization; in the under-training regime it changes the effective learning rate, and the same paper reports that it prevents the late divergence of a bfloat16 run. The two roles are different, and the page's statement is about the second.
- **[[Low-precision training]].** The divergence of [[dangelo2024why]] is reported for bfloat16 and not for float32, and the paper reports that even bfloat16 can still exhibit late-training spikes that irreparably harm model performance. What the precision changes numerically is not identified there.
- **[[Attention entropy collapse]] and [[QK-norm]].** The slow divergence of [[wortsman2023small]] is the growth of the attention logits, which collapses the attention weights towards one-hot vectors; qk-layernorm, the [[QK normalization]] of the queries and keys, mitigates it by raising the learning rate at which the run diverges. The paper's other instability, the divergence of the output logits, is mitigated by the z-loss.
- **[[Gradient clipping]].** Clipping bounds the size of one step by rescaling the gradient when its norm exceeds a threshold. The bfloat16 runs of [[dangelo2024why]] use it at norm one and still diverge, so on that evidence clipping is not sufficient for the late spike; the page states no more than that.
- **[[Slingshot mechanism]].** The slingshot is a cyclic growth and collapse of the weight norm under adaptive optimizers late in training.
- **What is open.** What sets the height and the period of a spike, and why a run that is stable in float32 diverges in bfloat16. The sources report the two as observations without a mechanism.
