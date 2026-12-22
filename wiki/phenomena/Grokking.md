---
type: phenomenon
summary: "Generalization that arrives long after the training data has been fitted."
aliases: [Delayed generalization]
home:
  - "[[Phenomena]]"
  - "[[Scale and emergence]]"
  - "[[Training dynamics]]"
prerequisites: ["[[Modular addition task]]"]
frameworks: []
models: ["[[Modular arithmetic tasks]]"]
status: partial
review: draft
---

> [!claim]
> A network trained on a small algorithmic dataset can reach near-perfect training accuracy while its validation accuracy stays at chance, and then, much later in training, its validation accuracy can rise to near perfect.

**Grokking** is the name that [[power2022grokking]] gave to this pattern: a long stretch in which the training loss falls and the test loss does not, followed by a delayed improvement in test performance with no change to the data, the objective or the architecture. It matters because early stopping, which is the usual answer to overfitting, would stop training before the improvement happens, and because the delay separates two things that are usually taken together: fitting the training data and learning a function that generalizes. The effect has become a testbed for asking what training does after the training loss is small, and which solution among the many that fit the data it selects.

## The phenomenon

The first setting is a table of a binary operation. The two operands and the result are presented as unrelated symbols, so the network sees no arithmetic or permutational structure and has to learn the operation from the equations it is given.

![[Modular addition task]]

[[power2022grokking]] trained a decoder-only transformer on such tables and observed the effect directly.

![[Grokking of transformers on binary operation tasks]]

The gap is not a small difference in accuracy. In the example of division modulo 97 with half of the pairs, training accuracy is near one after about $10^3$ steps, and validation accuracy stays at chance until about $10^5$ steps. The network has fitted the training set, and has done so with a solution that does not transfer.

A second regularity accompanies the first: the time to generalize is very sensitive to the size of the training set, while the time to fit it is not.

![[Learning time to generalise grows as the training data shrinks]]

The pattern has since been reported in several other settings: on modular addition with a one-layer transformer ([[nanda2023progress]]), on polynomial regression with a two-layer perceptron and no weight decay ([[kumar2023grokking]]), and on MNIST with a small training set and a large initialization ([[liu2022towards]]).

## The smallest model that shows it

The smallest setting in which two phases can be computed exactly is least squares with a small weight decay. Take $n$ samples with inputs $X \in \mathbb{R}^{n \times d}$ and labels $y$, and the loss $\mathcal{L}(\theta) = \lVert X\theta - y\rVert^2$. When the data can be interpolated, the loss is zero on the affine subspace $\mathcal{M} = \{\theta : X\theta = y\}$. Without weight decay, gradient flow from $\theta_0$ converges to the projection of $\theta_0$ onto $\mathcal{M}$. With a small weight decay, the flow first follows that trajectory, then drifts along $\mathcal{M}$ towards the point of smallest norm. The first phase takes a time of order one and the second a time of order $1/\lambda$. The same two phases are proved for general smooth losses whose solutions form a smooth surface.

![[Gradient flow with small weight decay has two timescales]]

In words: for any fixed time, the flow with a small weight decay follows the flow without it. On the time scale $1/\lambda$ it slides along the solutions in the direction in which the norm falls fastest. As $\lambda \to 0$, its end points approach points that meet the first-order conditions for the smallest norm among these solutions ([[Gradient flow with small weight decay converges to a minimum-norm stationary point]]).

[[boursier2025theoretical]] offer the slow drift as an explanation of grokking. The solution that is reached first often generalizes poorly after a large initialization. The drift then lowers its norm, and lower norms are associated with better generalization. In least squares the solution reached first and the one of smallest norm are the same only if $\theta_0$ is a linear combination of the training inputs, for example $\theta_0 = 0$. Otherwise the drift moves the parameters while the training loss stays near zero. The theorem is about optimization only: it assumes nothing about the data and says nothing about the test loss.

For least squares with many more features than examples, the test error has been added to the proof.

![[Gradient descent on ridge regression provably groks after a time of at least the order of the inverse weight decay]]

So a model without layers, features to learn or an adaptive optimizer can fit early and generalize late, for a reason that is fully known: the training data say nothing about most directions of the parameters, and only the weight decay clears what the random start left there. Whether the delay of a network has this reason is a question of its own. For networks that the theorems do not cover, the pattern is shown by simulation.

![[Grokking in matrix completion and a two-layer ReLU network]]

For addition, the smallest model with a representation is a pair of learned embeddings and a decoder. Each symbol gets a vector, the vectors of the two operands are added, and a decoder maps the sum to the predicted symbol. Generalization in this model coincides with the embeddings forming the additive structure of the task.

![[Structured representations predict generalisation on addition]]

## Explanations

The phenomenon is well established; its explanation in networks is not. The literature offers many, and the eleven below are stated here as conjectures, each so that a result can speak against it. About half of them claim only to be one possible or sufficient way to a delay, so several can be true, of different settings or of one. The table "Explanations and the evidence" on this page sets each against the results that bear on it.

### Where this stands

**Settled, in the small networks tested.**

- Weight decay is not necessary, and the weight norm need not fall. The box "Is weight decay necessary?" below lists the runs.
- A network whose weight norm is held high generalizes later ([[Clamping the weight norm after memorisation makes grokking delay exponential in the held norm]]).
- On modular addition the features that generalize grow while the test accuracy is still low ([[Grokking proceeds through memorisation, circuit formation and cleanup]]).

**Contested.**

- *Whether the features stand still until the training set is fitted*, as the account by a lazy start says. [[mohamadi2024why]] find almost no change of the tangent kernel before the fit ([[On modular addition the tangent kernel changes mostly after the training set is fitted]]). [[mallinar2024emergence]] train similar networks with another optimizer, and one of their two measures of the features improves almost steadily from the start on all four operations; the other is delayed on addition and subtraction.
- *Whether the weight norm acts through the size of the logits.* In a multilayer perceptron whose norm is held fixed under the cross-entropy loss it does so for the most part. Under the squared loss about half of the effect remains, and it is not known through what.

**What would decide.** Many experiments change the size of the initial weights or the strength of weight decay. The critical norm, the slow drift and the lazy start predict the same outcome of both ([[Enlarging the initialization or reducing the weight decay delays the sharp transition of a two-layer ReLU network on modular addition]]), so more of these will not decide. Two experiments could, and no result here reports them.

- Take the component along the weights out of the gradient under the squared loss. The account by the scaling of the logits is not claimed for this loss. If the delay vanishes all the same, the growth of the logits is not the whole reason why this intervention works.
- Follow the tangent kernel and the circuit in one run. If the kernel has turned towards the task before the training set is fitted and the network still groks, the lazy start does not explain that run.

### The generalizing solution takes longer to find

The most general form names no mechanism of neural networks at all: a solution that fits is found first because it is easy to reach, and something that prefers simpler solutions then moves the model to one that generalizes.

![[Grokking occurs when complex solutions are easier to reach than the simple ones regularisation favours]]

Its authors saw this in models without circuits or layers. A linear model and Gaussian process classifiers generalize late when their objective has a term for complexity, and do not when it is removed ([[Linear regression and Gaussian process classification grok only when the complexity term is kept]]).

The three accounts that follow say what is slow, and they look for it in the parts of the network, in its weights and in its features. The most detailed one is for circuits, and it starts from a network that can be read. A one-layer transformer that has generalized on modular addition implements a specific algorithm.

![[Fourier multiplication algorithm for modular addition]]

The algorithm is present before the test accuracy rises, and the rise is the last part of a longer process. The authors follow the process with two losses ([[Restricted and excluded loss]]). The restricted loss is what is left when the logits keep only the frequencies that the final algorithm uses. It falls as the algorithm forms. The excluded loss, on the training set, is what is left when only these frequencies are removed. It rises as the network comes to rely on them.

![[Grokking proceeds through memorisation, circuit formation and cleanup]]

So the rise is sudden only in the accuracy. The network makes steady progress during the plateau, and the accuracy does not show it until the memorising part is removed. [[nanda2023progress]] attributes the removal to weight decay, because the Fourier circuit fits the data with a smaller weight norm than the memorising solution. [[varma2023explaining]] makes this precise.

![[Grokking occurs when a slowly learned generalising circuit is more norm-efficient than the memorising one]]

It led its authors to a prediction that they then tested. For the same size of the logits, a circuit that memorises needs more norm the more examples it has to store, and one that computes the answer does not. So there should be a size of the training set below which memorising is the cheaper of the two. A network that has generalized and is then trained on fewer examples than that should lose what it learned, and it does: see [[A transformer that generalises falls back to low test accuracy on a small subset, at a size that weight decay does not move]]. A drift to the smallest norm among the solutions that fit would do the same, so this does not tell the two accounts apart.

A second account looks at which weights the network uses. A subnetwork that is cut out after generalization and trained again from the start generalizes with little delay.

![[Delayed generalization is due to the late discovery of a good subnetwork]]

A subnetwork cut out before the network generalizes does not have this effect, and neither does sparsity alone ([[A pruning mask taken after generalization begins removes most of the grokking delay]], [[Sparsity alone does not remove the grokking delay]]). Why the good subnetwork is found late, the authors do not say.

A third looks at the features. In the model with learned embeddings above, the decoder can fit the training set without any structure in the embeddings, and generalization has to wait for the structure.

![[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]]

Support also comes from a method that has no weights to decay and no gradient-based optimizer: a kernel machine that fits the training set exactly in every round and changes only its features from one round to the next. Its test accuracy stays near zero for several rounds, while the features improve, and then rises ([[A recursive feature machine groks modular arithmetic through block-circulant features]]). In the model with learned embeddings, [[liu2022towards]] show that the settings of the decoder decide which of four outcomes training has.

![[Four phases of learning]]

Grokking is here a matter of tuning: it lies between learning that generalizes at once and learning that never does. The authors find a comparable diagram for a transformer, where, unlike in the toy model, some weight decay makes generalization faster.

### The weight norm

There are two claims about the norm, and the evidence treats them differently. The strong one says that the norm has to come down.

![[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]

The weak one says that with weight decay a slow fall of the norm is one way to a delay, and how the delay grows as the weight decay shrinks. It is the least-squares case above, carried over to networks.

![[With weight decay the grokking delay is the time of a slow drift to smaller norm along solutions that already fit]]

The strong claim does not hold as stated. Networks grok while their norm grows ([[Grokking as delayed feature learning from a lazy start]], [[Grokking on modular arithmetic without explicit regularization]]), and a network whose norm is held at a value above the critical one groks all the same, later.

![[Clamping the weight norm after memorisation makes grokking delay exponential in the held norm]]

This seems to conflict with an earlier experiment by the same group, in which three one-layer transformers whose norm was frozen after memorisation did not grok within 30,000 steps ([[A calibrated first-passage law predicts grokking delay from the norm at memorisation]]). That paper concluded that the norm has to fall. The later one takes such runs to be late and not stopped: at 1.3 times the critical norm its own networks need about 28,000 steps, and under a shorter budget they would have seemed never to generalize. It does not report a longer run of the first network.

No result here contradicts the weak claim, which asks for less: it names one route and not the only one. In three settings the time to generalize grows roughly as the inverse of the weight decay, over a limited range ([[The time to generalize grows as the inverse of the weight decay in networks that grok]]), which the account by a lazy start expects as well. The norm at the time of memorisation, with a rate and a final norm fitted just after it, predicts the delay of a run with a mean error of about a third ([[The norm-separation delay law predicts grokking delay at memorisation time]]). But the norm at one moment does not set the delay. Rescaling the weights once after memorisation, to between 0.70 and 1.30 times the critical norm, moves the time to generalize by a factor of only 1.2, because the norm returns. Holding the norm between 0.90 and 1.15 times the critical one moves it by a factor of 7.3 ([[A one-shot change of the weight norm leaves the grokking time of an MLP nearly unchanged]]).

### A lazy start is followed by feature learning

A network can begin training in the lazy regime, where its output is approximately linear in the parameters and it fits the data like a kernel method with the features it has at initialization. If the initial kernel is misaligned with the target, that fit generalizes poorly, and the test loss improves only once the features change.

![[Grokking arises when a network first fits in the lazy regime and leaves it late]]

The account names what makes the first solution bad and leaves open what ends it. In the regression of [[kumar2023grokking]] gradient descent does so by itself, while the norm of the parameters rises.

![[Grokking as delayed feature learning from a lazy start]]

In the theorem of [[lyu2023dichotomy]] weight decay does it, at a time close to the logarithm of the initial scale divided by the weight decay.

![[Large initialization and small weight decay give a sharp change from kernel to max-margin bias]]

In words: until shortly before that time the network classifies like a linear classifier on the features it has at the start. Shortly after it, its weights point towards a solution of the maximum-margin problem of the network. The theorem says which solution training has at each time and nothing about the test error. In sparse linear classification and in matrix completion the authors show that the first solution generalizes poorly and the second well, and they also construct cases in which it is the other way round. [[boursier2025theoretical]] joins the lazy account and the weak claim about the norm in another way: a lazy start gives the poor first solution, and the slow drift to a smaller norm comes after it.

What separates this account from the norm is the scale of the output, which can be changed without touching a weight. On MNIST the delay vanishes when that scale is made small and the initial weight norm is left as it was ([[Output scale controls grokking on MNIST and a one-layer transformer]]). The scale is not a switch that works everywhere: in networks with two hidden layers trained without regularization, which do not generalize at the usual scale, no other scale that was tried makes them do so ([[No output scale tried induces grokking in two-hidden-layer networks trained without regularization]]).

### What the loss and the optimizer do

Under the cross-entropy loss a network that classifies its training set correctly can go on lowering the loss by scaling its outputs, without changing a single prediction.

![[Scaling of the logits after overfitting delays generalization under the cross-entropy loss]]

Two interventions speak for it. Without weight decay, taking the component along the weights out of each gradient lets networks generalize with no phase of overfitting before ([[Removing the gradient component along the weights removes the overfitting phase before generalization]]). This also keeps the weights from being scaled up, so accounts by the norm could expect the same. The second intervention does single out the logits: at one fixed weight norm, dividing the outputs by a temperature moves the delay as far as a change of the norm by 15% does.

![[At a fixed weight norm an output temperature moves the grokking delay as far as the norm does under cross-entropy]]

This also says through what a held weight norm acts under this loss: mostly by setting the size of the logits. Under the squared loss the targets fix that size. The norm then has about half the effect, and it is not known through what ([[Under the squared loss the weight norm moves the grokking time about half as much and not through the logit scale]]).

A different account places the cause in the instability of adaptive optimizers. Without regularization, the norm of the last layer can alternate between growth and plateau late in training, and jumps in validation accuracy coincide with the transitions ([[Grokking at the onset of slingshots]]).

![[Grokking without explicit regularization happens at the onset of slingshots of an adaptive optimizer]]

The claim is limited to small transformers trained by an adaptive optimizer without explicit regularization, and no result here contradicts it there. The source itself reports grokking without the instability when the weights and features of the last layer are normalized. Outside these limits slingshots are not needed: many one-layer transformers grok without them when they have weight decay ([[Slingshots are not necessary for grokking of one-layer transformers trained with weight decay]]).

The last account of this group puts the cause in the noise of SGD. With an L2 penalty, a linear network with three or more layers of weights can have several stable states that differ in how many features they have learned. The authors expect the same of nonlinear networks. A network in a poorer state would wait there until the noise takes it over a barrier.

![[Grokking is an escape driven by SGD noise from a metastable state that the L2 penalty creates]]

Its authors test it in a linear network with three layers of weights and two modes. Started in a state that lacks one mode, the network stays there for thousands of epochs and then learns the mode abruptly ([[A deep linear network started without one of its modes learns it abruptly after thousands of epochs of SGD]]). At one batch size, the logarithm of the waiting time grows in proportion to the inverse of the learning rate ([[The escape of a deep linear network from a state of lower rank takes exponentially longer as the learning rate falls]]). The distance from grokking on the usual tasks is large. The network was put into the poorer state by hand, and from a random start there is no delay. The training set is not fitted before the jump. That the same happens in nonlinear networks is argued and not measured. Noise is also not needed for every delay, since networks trained on the full batch grok too ([[Grokking on modular arithmetic without explicit regularization]]).

### What is measured

Last, a delay in accuracy need not be a delay in learning.

![[The grokking jump can be an artifact of thresholding two losses that decay together]]

This is a question to ask of each run and not a rival of the other ten. It applies to a linear student of a linear teacher, and to the student and teacher networks on which the critical norm was first shown. There the training and the test loss fall together, and only the accuracy, which counts errors below a threshold, is late ([[The student-teacher delay of Omnigrok is in the thresholded accuracy and not in the loss]]). It does not cover the runs on modular arithmetic in which the test loss itself stays high long after the training set is fitted ([[nanda2023progress]]), or rises until the network generalizes, as for division in [[power2022grokking]] and for addition in [[gromov2023grokking]].

## How robust is it?

The observation has been reproduced across tasks, architectures and optimizers.

- **Tasks.** Binary operations modulo 97 and in a permutation group ([[power2022grokking]]); modular addition with primes 53, 109 and 113 ([[nanda2023progress]]); polynomial regression ([[kumar2023grokking]]); MNIST with 1,000 examples ([[liu2022towards]]).
- **Architectures.** One- and two-layer transformers ([[nanda2023progress]], [[power2022grokking]]) and multilayer perceptrons ([[kumar2023grokking]], [[gromov2023grokking]]). Models that are not neural networks show it too: recursive feature machines ([[mallinar2024emergence]]), linear models ([[levi2023grokking]], [[xu2026grok]]) and Gaussian process classifiers ([[miller2023grokking]]).
- **Optimizers.** Adam ([[power2022grokking]]), AdamW ([[nanda2023progress]]) and plain gradient descent, the last on the polynomial task ([[kumar2023grokking]]) and on modular arithmetic with the squared loss ([[gromov2023grokking]]).
- **Where it does not appear.** With 60% or more of the pairs in the modular addition task the network generalizes immediately, and with 10% or 20% it does not grok within the budget ([[nanda2023progress]]). For a larger prime, 401, the paper could not induce grokking by varying weight decay. Some operations are only memorized at every data fraction tried ([[power2022grokking]]). When the model sees fresh data at every step, training and test performance move together and there is no gap ([[nanda2023progress]]); [[kumar2023grokking]] states the same condition as the infinite-data limit.
- **What shortens the delay or removes it.** More weight decay in the one-layer transformer ([[nanda2023progress]]), a smaller output scale ([[kumar2023grokking]]), and a weight norm held at a small constant value ([[liu2022omnigrok]]).
- **What stops the network from generalizing.** In the one-layer transformer, taking weight decay away. Dropout can take its place, an $\ell_1$ penalty cannot ([[nanda2023progress]]). In a small transformer trained with Adam and no weight decay, a larger constant in the denominator of Adam's update, which also ends the slingshots ([[thilak2022slingshot]]).

> [!contested] Is weight decay necessary?
> Not in general. Networks grok without it on polynomial regression, where the parameter norm rises ([[kumar2023grokking]]), on modular addition with the squared loss and plain gradient descent ([[gromov2023grokking]]), and on clusters in an XOR pattern ([[xu2024benign]]). Two-layer transformers trained with Adam on modular division do too, and their validation accuracy starts to rise only after about $10^5$ steps ([[power2022grokking]]; [[thilak2022slingshot]], with the cross-entropy loss). Without weight decay the rise can be slow and not sudden ([[Without weight decay a two-layer network on modular addition groks slowly, not sharply]]).
>
> [[nanda2023progress]] reports that one-layer transformers on modular addition do not grok without weight decay or another regularizer. [[prieto2025grokking]] give a reason that belongs to the arithmetic of the computer: in single precision the cross-entropy loss of a fitted network rounds to zero, and learning ends ([[Softmax Collapse stops grokking in float32 cross-entropy training without weight decay]]). With a loss that avoids this, a multilayer perceptron groks on the same task without regularization. They say that this holds for transformers too. The run they show is a one-layer transformer on modular subtraction, which generalizes without weight decay once the component along the weights is taken out of each gradient. A one-layer transformer trained by plain gradient descent with a penalty of only $10^{-20}$ groks as well ([[mohamadi2024why]]). No result here repeats the run of [[nanda2023progress]], with AdamW and 30% of the pairs, with a loss that does not round to zero.

![[Regularisation and limited data for grokking in one-layer transformers]]

The order of the training examples matters as well. [[kotte2026order]] trained small transformers on six algorithmic tasks and showed every example equally often. When the whole training stream is sorted by difficulty, the networks on four of the six tasks do not reach 90% validation accuracy within the step budget. In random order they do.

![[A difficulty sort blocks grokking at fixed exposure]]

What counts is how long training stays on one part of the difficulty range. Sorting inside each epoch costs little ([[A curriculum applied within epochs costs little on six algorithmic tasks]]), longer sorted stretches cost more ([[The delay of a difficulty sort grows with the length of the sorted stretches]]), and mixing in examples from the whole training set brings the rise back ([[Random and difficulty-selected subsets delay the transition, and replay from the whole training set restores it early]]). Two limits apply. Only three of the six tasks show grokking in the strict sense, and there it is mild. And most of the sorted runs that never generalize have not fitted the training set either.

## What is not understood

- **Whether the held-norm experiments explain free training.** In a multilayer perceptron whose weight norm is held fixed under the cross-entropy loss, the delay follows the size of the logits. In free training the norm, the size of the logits and the pull of weight decay change together. No result here says whether the delay of a free run is the one that the sizes of its logits along the way would give.
- **When the transition happens.** No result here predicts when a nonlinear network of finite size generalizes from the task, the architecture and the hyperparameters alone; [[Onset of grokking]] states the question. Two laws start from the norm at the moment the training set is fitted, with mean errors between about 18% and 35% in most settings and 67% in one ([[The norm-separation delay law predicts grokking delay at memorisation time]], [[A calibrated first-passage law predicts grokking delay from the norm at memorisation]]). Both need constants fitted on the run itself or on runs like it. For linear models formulas and bounds give the delay ([[A linear student of a linear teacher groks, with a delay set by the ratio of dimension to samples]], [[Gradient descent on ridge regression provably groks after a time of at least the order of the inverse weight decay]]). For a two-layer network on clusters in an XOR pattern, a theorem gives a step at which the test error is near chance and a range of later steps at which it is small ([[A two-layer ReLU network on XOR cluster data groks to benign overfitting]]).
- **From norm to test error.** That the drift to a smaller norm lowers the test error is proved for ridge regression. For networks it is supported by other work and by simulations. The way to generalization need not lead to a smaller norm: in the polynomial regression and the modular addition of [[kumar2023grokking]] the solution that generalizes has a larger norm than the one the network started from.
- **Why the generalizing solution is found.** The circuit account shows that a generalizing circuit exists and is formed before the accuracy rises, but not why training finds it. [[nanda2023progress]] discusses lottery tickets, random walks and other pictures. Arguing from the example of induction heads in language models, it finds the lottery-ticket picture the most explanatory, and suspects that all contribute.
- **The relation to double descent.** [[power2022grokking]] say the phenomenon "might be distinct" from double descent, because the second descent of the loss happens far after the training loss first becomes small and accuracy does not behave non-monotonically; [[liu2022towards]] call it "somewhat reminiscent" of epoch-wise double descent.
- **Beyond small tasks.** The accounts by circuits are for a few algorithmic tasks and small networks, and the authors of [[nanda2023progress]] say that scaling theirs to larger models and other tasks is open.
