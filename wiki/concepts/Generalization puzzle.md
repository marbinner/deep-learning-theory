---
type: concept
summary: "Networks fit random labels perfectly yet generalize on real ones, so capacity alone cannot explain generalization."
home: "[[Generalization]]"
prerequisites: ["[[Linear regression]]"]
frameworks: []
models: []
explains: ["[[Memorization of random labels]]"]
status: open
review: draft
---

> [!claim]
> Standard networks fit a random labelling of their training data perfectly while their test error is at chance, so no capacity-based explanation of generalization separates a network trained on real labels from the same network trained on random ones.

**The generalization puzzle** is the mismatch between what classical learning theory says a model must be able to do to generalize and what deep networks do: the theory treats the ability to fit noise as a danger sign, while the same ability is present in networks that generalize well, and removing the real labels removes the generalization. The puzzle was posed by [[zhang2017understanding]], who replaced the labels of CIFAR-10 and ImageNet by random ones and found that the networks still fit, and it is the question that the rest of this hub is about: what property of a model, an algorithm or a dataset explains why a network that can fit anything generalizes on real data.

## Intuition

The randomization test changes one thing and holds everything else fixed. The labels of a training set are replaced by uniform random labels; the architecture, the number of parameters, the optimizer and the hyperparameters stay as they were. If a network's ability to fit its training data were what made it generalize, the test could not change the test error much: the same class of functions is available in both runs, and the network has the same capacity to use it. What happens instead is that the test error jumps to chance. The capacity of the model, in the sense of the size of the class of functions it can represent, is therefore the same in the two runs and cannot be what explains the difference between them.

[[zhang2017understanding]] draw three consequences from this, which they list in their introduction [[zhang2017understanding]]:

1. The effective capacity of the networks is sufficient for memorizing the entire training set.
2. Optimization on random labels remains easy: training time grows only by a small constant factor compared with training on the true labels.
3. Randomizing the labels is solely a transformation of the data, and leaves every other property of the learning problem unchanged.

The first consequence rules out the classical explanations. The Rademacher complexity of a hypothesis class measures its ability to fit random signs, and the paper infers from the test that this ability is large for the classes of these networks: it expects the Rademacher complexity to be about one, which is its trivial upper bound, and says that this does not lead to useful generalization bounds in realistic settings. The VC dimension and the fat-shattering dimension are large for the same reason, unless the network is further restricted, and the norm-based bounds that do apply to restricted networks do not, in the authors' words, seem to explain the observed generalization behavior [[zhang2017understanding]]. Uniform stability is a property of the algorithm rather than of the class, but it does not take the labels into account, so it cannot separate the run on true labels from the run on random ones either [[zhang2017understanding]]. What remains is the algorithm's behaviour on the data at hand, which the classical measures do not see.

## The smallest model that shows it

The capacity to fit an arbitrary labelling is not special to deep networks. Take a [[linear predictor]] fitted by least squares: inputs $x_1, \dots, x_n$ in $\mathbb{R}^d$ and any label vector $y \in \mathbb{R}^n$, with $d \ge n$. The equation $X w = y$ has a solution for every $y$ whenever the design matrix has rank $n$, and then there are infinitely many solutions to choose from: the linear predictor interpolates any labelling. The minimum-norm solution is what [[gradient descent (definition)|gradient descent]] from [[zero initialization]] reaches [[hastie2022surprises]]. In the language of the puzzle, a linear model with at least as many parameters as samples has enough effective capacity to memorize any labelling, and the randomization test can be run on it: fit the random labels exactly, and the test error is at chance, because the fit carries no information about the test inputs. What the linear model does not show is the second half of the puzzle: it offers no reason why the same model, trained on real labels, generalizes.

The second half is where deep networks differ from the linear model in the experiments, not in what they can represent. [[arpit2017closer]] report that real and random data are fitted in qualitatively different ways, and that with partially random labels the network learns the real patterns first. The capacity to fit anything is shared by the linear model and the network; the difference is in what gradient-based training of the network does on real data.

## Formal statement

The puzzle is an empirical observation and a theorem about capacity, not a single formula. The three statements below are what [[zhang2017understanding]] establish: the fit of random labels, its gradual version under partial corruption, and the failure of explicit regularization to prevent it.

![[Deep networks fit random labels]]

The theorem that makes the capacity precise is a statement about representation, not about training.

![[Two-layer ReLU networks can represent any labelling of a finite sample]]

The construction has one hidden unit per training point. It says that a setting of the weights exists for every labelling; it does not say that stochastic gradient descent finds it, and it does not distinguish a network that generalizes from one that does not.

![[Deep networks fit corrupted labels and lose accuracy gradually]]

The corruption curve locates the puzzle between its two ends. At zero corruption the network is accurate on the test set; at complete corruption it still fits, and its test error is at chance. Every level between is fitted perfectly too, and the test error falls steadily as the corrupted fraction falls: the network captures the remaining signal while it fits the noisy part, and the harm from the wrong labels grows with their number.

## Evidence and limits

The evidence for the puzzle is the body of experiments of [[zhang2017understanding]] and [[arpit2017closer]], and its limits are what those papers leave open.

The fit of random labels is reported for standard image classifiers: Inception, AlexNet and multilayer perceptrons on CIFAR-10, and Inception V3 on ImageNet, across several randomizations of the labels and of the inputs. The result is one architecture family and two datasets wide, not a law about all models: the paper does not test recurrence, attention or non-visual data, and it does not test every architecture that is used in practice.

[[arpit2017closer]] ask what the network does differently when the labels are real. They report that training on real and random data differs in how examples are fitted and in how sensitive the loss is to each example, and that with partially random labels the network reaches its best clean validation accuracy before it fits the training set.

![[Training on random labels differs qualitatively from training on real labels]]

![[Networks learn simple patterns before fitting random labels]]

These are observations, not a theory: they say that the path of gradient descent on real data is not the path of brute-force memorization, but they do not say what the network learns that makes the path generalize. The authors themselves conclude that it is unclear why networks find generalizable solutions on real data, and suggest that the answer depends on the data as well as on the architecture and the optimizer [[arpit2017closer]].

Explicit regularization does not dissolve the puzzle, and the same papers show what it can and cannot do. [[zhang2017understanding]] report that weight decay, [[Dropout (definition)|dropout]] and data augmentation do not reliably prevent the fit of random labels, and that the networks generalize on true labels with all explicit regularizers removed.

![[Explicit regularization does not reliably prevent fitting random labels]]

[[arpit2017closer]] find the complementary fact: regularizers can slow the rate at which random labels are fitted while the best clean accuracy stays roughly the same, which makes regularization a knob on the speed of memorization rather than an explanation of generalization.

![[Regularization can slow memorization without hurting clean accuracy]]

What the puzzle rules out is narrower than it first looks. It rules out explanations by the capacity of the hypothesis class alone: the classes of these networks are rich enough to fit random labels, and the paper expects the bounds built on that capacity not to be useful for them. It does not rule out every bound that mentions capacity: the fat-shattering bound of Bartlett (1998) does not apply to the ReLU networks tested here, the norm-based bounds of Neyshabur et al. (2015) do not seem to explain the observed behaviour, and the data-dependent accounts are untouched by the randomization test, which changes the labels and nothing else. [[zhang2017understanding]] state their conclusion as a challenge: a precise formal measure under which these enormous models are simple has yet to be discovered, and the ease of optimization on random labels shows that the reasons optimization is easy must be different from the true cause of generalization [[zhang2017understanding]].

## Relation to other ideas

The puzzle is the reason the rest of this hub exists, and its neighbours are the answers it has not yet received.

- [[Memorization of random labels]] is the phenomenon the randomization test exhibits; this page is what the phenomenon implies for explanations of generalization.
- [[Overparameterization]] and [[Interpolation]] are the regime in which the puzzle lives: the networks that fit random labels have far more parameters than training examples and interpolate their data exactly, and both pages ask what that regime changes.
- [[Double descent]] and [[Benign overfitting]] are the linear-model counterparts: test error can peak at the interpolation threshold and fall again, and interpolating noisy labels can cost little, so fitting noise is not always fatal. The randomization test shows what happens when the labels carry no signal at all.
- [[Uniform convergence]], [[Rademacher complexity]] and [[Algorithmic stability]] are the classical explanations that the test rules out for these networks, each for the reason given in the Intuition section.
- [[Implicit bias of gradient descent]] is the direction the puzzle points to: if the class cannot separate the runs, the algorithm's choice among the interpolating solutions can. The pages under "Implicit bias" in this hub collect what is known about that choice.
- [[Effective capacity of a learning algorithm (definition)]] is the notion [[arpit2017closer]] formalize to say what the randomization test measures: the set of hypotheses the algorithm can reach, which for these networks contains the random-label fits and depends on the data.

What is open is the question the hub asks: a property of the model, the algorithm or the data that predicts, for networks of the same capacity, which ones generalize. [[zhang2017understanding]] and [[arpit2017closer]] agree that no such property is known; the experiments above are the shape of the search for one.
