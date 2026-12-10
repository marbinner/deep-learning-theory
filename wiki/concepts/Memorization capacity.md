---
type: concept
summary: "How many arbitrary input-label pairs a network of a given size can fit exactly."
home: "[[Expressivity]]"
prerequisites: ["[[Memorization of random labels]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A network can fit any labelling of a training sample once it has enough parameters, and the smallest model that shows this is a linear predictor with at least as many parameters as samples; beyond that, the size a network needs to memorize depends on the geometry of the inputs.

**Memorization capacity** is how many arbitrary input–label pairs a model of a given size can fit exactly. It is the finite-sample counterpart of the expressivity questions of the rest of this hub: not what functions of the whole input space a network can represent, but what labellings of a finite sample it can reproduce. The question was put by [[zhang2017understanding]], who observed that standard networks fit randomly labelled data perfectly, and proved that a two-layer ReLU network with $2n + d$ weights can represent any function on a sample of $n$ points. The same ability is already present in a linear model with at least as many parameters as samples, which is why [[zhang2017understanding]] appeal to linear models to see what capacity alone can and cannot explain. What remains is how the size needed to memorize grows with the sample and with the geometry of the inputs, which [[rajput2021]] study for threshold networks under a minimum-distance condition.

## Intuition

The capacity to fit an arbitrary labelling is not special to deep networks, and it is not the same as generalization. Take a [[linear predictor]] fitted by least squares: inputs $x_1, \dots, x_n$ in $\mathbb{R}^d$ and any label vector $y \in \mathbb{R}^n$. When $d \ge n$ and the design matrix has rank $n$, the equation $Xw = y$ has a solution for every $y$, so the linear predictor interpolates any labelling ([[A two-layer linear network fits any labelling once its parameters outnumber the samples]]). The fit carries no information about the test inputs when the labels are random, so the test error is at chance. This is the observation behind [[Memorization of random labels]]: the network, its size and its optimizer are unchanged when the labels are randomized, so the jump in test error is not explained by a change in the model.

The distinction that matters is between representation and training. A capacity theorem says that a setting of the weights exists for every labelling; it does not say that a training algorithm finds one, and it does not distinguish a network that generalizes from one that does not. [[zhang2017understanding]] are explicit that the reasons optimization remains easy on random labels must differ from the true cause of generalization. What the capacity question does answer is the first of the three consequences they draw from the randomization test: the effective capacity of the networks is sufficient for memorizing the entire training set.

## The smallest model that shows it

The smallest model with memorization capacity is a linear predictor with at least as many parameters as samples. With $n$ inputs in $\mathbb{R}^d$ and $d \ge n$, the design matrix $X$ has $n$ rows and $d$ columns; when it has rank $n$, the system $Xw = y$ is solvable for every label vector $y$, and there are infinitely many solutions when $d > n$ ([[A two-layer linear network fits any labelling once its parameters outnumber the samples]]). The [[Minimum-norm least squares estimator]] is one solution that [[gradient descent (definition)|gradient descent]] from [[zero initialization]] reaches. The linear model shows the whole of the capacity question in one line of linear algebra, and it shows its limit too: it offers no reason why the same model, trained on real labels, generalizes.

The first genuinely non-linear model that shows it is a two-layer ReLU network. [[zhang2017understanding]] prove that one hidden unit per training point suffices.

![[Two-layer ReLU networks can represent any labelling of a finite sample]]

The construction chooses the hidden weights so that the activations of the points form an invertible lower-triangular matrix, and then solves for the output weights. It is a statement about representation: it says that a setting of the weights exists, not that stochastic gradient descent finds one.

## Formal statement

The capacity to memorize is a property of a model class and a dataset, made precise by the definition below.

![[Memorization of a dataset (definition)]]

The two theorems below state the finite-sample capacity of two model classes: ReLU networks without any condition on the inputs, and threshold networks under a minimum-distance condition.

![[Two-layer ReLU networks can represent any labelling of a finite sample]]

![[A two-layer linear network fits any labelling once its parameters outnumber the samples]]

The threshold-network results bound the size in terms of the geometry of the inputs. [[rajput2021]] define [[Inputs separated by a minimum distance]] and show that a threshold network needs almost-linearly many neurons to memorize any such dataset.

![[A threshold network memorizes any separated dataset with almost linearly many neurons]]

The matching lower bound shows that the dependence on the minimum distance is real: as the points are allowed closer together, the first layer must grow.

![[A separated dataset forces a threshold network to use many first-layer neurons]]

## Evidence and limits

The evidence for memorization capacity is a theorem about representation and a body of experiments about training. The theorems say that a fit exists; the experiments say that training finds it for the architectures tested.

![[Deep networks fit random labels]]

The fit is reported for standard image classifiers on CIFAR-10 and ImageNet, across several randomizations of the labels and of the inputs. It is tested on a few architectures on two datasets in the cited papers, not a law about all models.

The limits are as important as the evidence. The capacity theorems are about representation, not optimization: they do not say that gradient descent finds the fit, and [[zhang2017understanding]] stress that the ease of optimization on random labels is a separate question from the cause of generalization. The threshold-network bounds of [[rajput2021]] hold under a minimum-distance condition that the ReLU bound does not need, and the source states that it studies memorization only and does not discuss generalization. The source also notes that the threshold activation prohibits neurons from passing amplitude information to deeper layers, which it calls the biggest obstacle in its construction; [[zhang2017understanding]] place no condition on the inputs.

Explicit regularization does not remove memorization capacity, only slows its use. [[arpit2017closer]] report that regularizers can slow the rate at which random labels are fitted while the best clean accuracy stays roughly the same.

![[Regularization can slow memorization without hurting clean accuracy]]

They also report that training on real and random data differs qualitatively, and that with partially random labels the network learns the real patterns first.

![[Training on random labels differs qualitatively from training on real labels]]

![[Networks learn simple patterns before fitting random labels]]

These are observations, not a theory of capacity: they say that the path of gradient descent on real data is not the path of brute-force memorization, but they do not say what the network learns that makes the path generalize.

## Relation to other ideas

- [[Memorization of random labels]] is the phenomenon that the capacity theorems explain: the networks fit random labels because they can, and the test error is at chance because the fit carries no signal.
- [[Generalization puzzle]] is the question the capacity result raises: if the capacity to fit anything is present in networks that generalize and in networks that do not, what explains the difference.
- [[Interpolation]] and [[Overparameterization]] are the regime in which memorization capacity lives: the models that fit random labels have far more parameters than training examples and interpolate their data exactly.
- [[VC dimension of neural networks]] and [[Storage capacity of the perceptron]] are the classical measures of capacity that the randomization test shows to be too coarse for modern networks: the VC dimension and the fat-shattering dimension are large enough to fit random signs, so the bounds built on them are vacuous.
- [[Effective capacity of a learning algorithm (definition)]] is the notion [[arpit2017closer]] formalize to say what the randomization test measures: the set of hypotheses the algorithm can reach, which for these networks contains the random-label fits and depends on the data.
- [[Minimum-norm least squares estimator]] is the particular interpolant that a specific algorithm reaches, which is how the linear capacity result connects to training.

What is open is the relationship between the capacity to memorize and the ability to generalize: [[zhang2017understanding]] state that a precise formal measure under which these large models are simple has yet to be discovered.
