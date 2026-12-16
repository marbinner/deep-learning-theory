---
type: phenomenon
summary: "Which examples a network learns early, forgets and learns again, or never fits, and how consistent that order is across runs and architectures."
home: "[[Phenomena]]"
prerequisites: ["[[Stochastic gradient descent (definition)]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> Under stochastic gradient descent on a single classification task, some training examples are never forgotten once learnt and some are forgotten again and again, the counts of forgetting events are stable across seeds and transfer across architectures, and removing the least forgotten examples costs little test error ([[toneva2019empirical]]).

**Example difficulty** is the observation that the training examples of one dataset are not learned alike. [[toneva2019empirical]] measured it by *forgetting events*: an example is forgotten when the network, which classified it correctly at one presentation of it in a minibatch, misclassifies it at the next presentation of it, and learns it again at a later one. Counted over a whole run, the counts spread from zero to many: on MNIST, 91.7% of the training examples are never forgotten by any of five seeds, on CIFAR-10 31.3%, and on CIFAR-100 7.62%. The observation matters for two reasons the source draws out. It gives a measure — the forgetting count — that ranks examples by whether training forgets them consistently, which loss-based measures of hardness do not look at (line 61 of the source: such measures "do not consider whether some examples are consistently forgotten throughout learning"). And the ranking is actionable: the examples at the easy end can be removed from the training set, up to 30% of CIFAR-10, with test error kept, which the source reads as evidence that the frequently forgotten examples play the part of support vectors.

## The phenomenon

The measurement is per example and per update. A classifying network trained by stochastic gradient descent is watched at every presentation of every training example in its minibatches: the example is correct or incorrect at that presentation, and a flip from correct to incorrect is a forgetting event ([[Forgetting event]]). The count of these flips over one run is the [[Forgetting count]] of the example; examples that are never correctly classified do not count as learnt and so are not unforgettable. [[toneva2019empirical]] records the counts this way; the 200 epochs it states are those of its CIFAR-10 ResNet18 runs (lines 189, 678).

The distributions the counts form are strongly skewed, and the skew depends on the task. On [[MNIST]], [[Permuted MNIST]], [[CIFAR-10]] and [[CIFAR-100]], trained under the setups of the source, the share of examples that five seeds all never forget falls from 91.7% to 7.62% as the task grows harder, and the tail of frequently forgotten examples grows with it ([[toneva2019empirical]]).

![[The share of unforgettable examples falls as the task grows harder]]

The counts are largely the same from run to run. Between two of ten random seeds the per-example counts on CIFAR-10 correlate at 89.2% on average, and between two sets of five seeds at 97.6%; a control that applies the same gradients in shuffled order, so that the updates carry no learning signal but keep their statistics, forgets an example at most twice over the whole run. The ordering is also much the same whatever point in the run it is read at and whatever network computes it: the ranking by counts stabilizes after about 75 epochs of a 200-epoch run, a simpler two-convolutional-layer network finds largely the same unforgettable examples as the ResNet18 whose counts they replace, and a WideResNet trained on data pruned by another architecture's ordering still performs near optimally ([[toneva2019empirical]]).

![[Forgetting counts are stable across seeds and runs]]

![[Forgetting orderings transfer across architectures and epochs]]

Two measurements say what the frequently forgotten examples are like. When 20% of the CIFAR-10 labels are randomized, the noisy examples collect the forgetting: they are the most forgotten, none of them is unforgettable, and the same example forgets much more under its noisy label than under its true one; adding Gaussian pixel noise to inputs gives a similar distribution. And the flips happen deep in the wrong region: the mean misclassification margin at the events of an example — the correct class's logit minus the largest logit among the others, negative by definition — has Spearman correlation $-0.74$ with the example's count, so frequent forgetting happens at large margins, not at close calls ([[toneva2019empirical]]).

![[Noisy labels concentrate the forgetting]]

![[The number of forgetting events correlates negatively with the misclassification margin]]

The consequence for the dataset is the last piece. Retraining from scratch on subsets selected by increasing forgetting count keeps the test error of the full-data model: 30% of CIFAR-10 removed with comparable performance, 35% with degradation below 0.2%, where a random subset of the same size drops performance rapidly; up to 50% of permuted MNIST and 80% of MNIST go the same way. The most forgotten end is different again: removing contiguous chunks of the most forgotten examples costs more than removing random ones, and at the very top the source reads the cost as outliers and mislabeled examples hurting performance ([[toneva2019empirical]]).

![[Removing the least forgotten examples costs little test error]]

## The smallest model that shows it

[[toneva2019empirical]] derives no model of the skew of the forgetting counts; it reports the phenomenon from experiments on trained classifiers and lists the theory as future work. What it does isolate is the smallest setting in which it has been observed, and it is a small one: a two-convolutional-layer network with one fully connected layer of 50 units on MNIST, trained by stochastic gradient descent with momentum, shows the peak of never-forgotten examples at 91.7% and the long tail behind it, and the same measurement on the harder permuted version of the same data — the same images with one fixed permutation of the pixels — already cuts the peak to 75.3%. The ordering the counts induce is what carries: the examples at the easy end can be removed at fractions that shrink as the task gets harder (80% of MNIST, 50% of permuted MNIST, 30% of CIFAR-10).

One calculation bears on the same ground from the other side. In the [[Linear regression|linear regression]] model of [[weinshall2020theory]], where the difficulty of an example is the loss of the optimal hypothesis on it — its [[Ideal difficulty score]] — the [[Expected convergence rate of SGD|expected convergence rate]] of one stochastic gradient step is monotonically decreasing in the difficulty score, at a fixed score whose two labels are equally likely. Harder examples are learned slower, in that model and at that step; whether the same ordering produces the forgetting counts of trained networks is not shown by any source the wiki holds.

![[The expected convergence rate of SGD decreases with the ideal difficulty score in linear regression]]

## Explanations

[[toneva2019empirical]] offers no theory, and lists understanding forgetting events from a theoretical perspective as future work. What it offers are readings of its measurements, each tied to an experiment.

**The frequently forgotten examples are the atypical ones, and noisy labels are the extreme case.** The most forgotten CIFAR-10 examples look ambiguous on inspection — a truck on a brown background, among others — and when labels are randomized the noisy examples collect the forgetting ([[Noisy labels concentrate the forgetting]]). [[toneva2019empirical]] reads this as evidence that highly forgettable examples exhibit atypical class characteristics, and its CIFAR-100 measurement supports the reading: the 36 most forgotten examples of that dataset are all images that appear under more than one label. This is an identification of what the counts track, not an account of why training flips on them.

**The counts measure distance to the decision boundary, and the forgettable examples are the support vectors.** The misclassification margin at the events correlates strongly with the count, and the removal experiment shows the test error survives without the unforgettable examples. [[toneva2019empirical]] connects both to the result that gradient descent on separable data converges in direction to the [[Maximum-margin classifier|maximum-margin separator]] ([[soudry2018implicit]]): the paper reads the frequently forgotten examples as analogs of support vectors, important for the generalization performance of the model. It states this as an interpretation — "forgettable training points may be considered as analogs to support vectors" — and its own numbers do not measure the boundary.

**The share of unforgettable examples tracks the intrinsic dimension of the task.** The fall of the peak from MNIST to the harder datasets goes with the fall of the intrinsic dataset dimension of [[li2018measuring]] — the codimension in parameter space of the solution set: 290 for MNIST against 1,400 for permuted MNIST, the two datasets whose dimensions the source states. The source suggests the correlation; it does not measure the dimension of CIFAR-10 or CIFAR-100, and it does not measure the mechanism.

What would tell these apart, as the writer reads them: the atypicality account says the counts follow the labels' relation to the class, which the label-randomization experiment shows they do; the support-vector account says the pruned examples are the ones the maximum-margin solution would drop, which no source in this wiki has checked against a computed boundary; the intrinsic-dimension account says the peak's share falls with the dimension across tasks, which the two datasets whose dimensions [[toneva2019empirical]] states (MNIST 290, permuted MNIST 1,400) are consistent with. None of the three is a derivation of the counts from a training dynamic, and the paper is explicit that the theory is missing.

## How robust is it?

The phenomenon is measured on four datasets — MNIST, permuted MNIST, CIFAR-10, CIFAR-100 — and four architectures: the two-convolutional-layer network, a ResNet18 with cutout, a WideResNet-28-10 trained with Adam, and the small convolutional network of the transfer experiment. Across them the three properties that make the counts useful hold: the counts are stable across seeds (89.2% mean correlation between seed pairs), stable over training time (the ranking settles after about 75 epochs), and stable across architectures (the transfer experiment of the previous section). The chance control bounds what the metric can produce without a learning signal at two events per example at most, and the 100-seed confidence intervals are tight at the easy end, so the ranking of the least forgotten examples is not an artifact of one run ([[toneva2019empirical]]).

The paper names one limit of its method: the ordering has to be computed from a previous run (line 191). Beyond that, every measurement of [[toneva2019empirical]] is supervised image classification with convolutional networks; no source the wiki holds reports the counts for a transformer, for a language-modeling run, or for a setting without labels to forget. The counts are lower bounds by construction, recorded only at the presentations of an example in minibatches. And the two ends of the ordering behave differently: the easy end is safely removable, while the most forgotten examples can be harmful to keep, which the paper connects to mislabeled data but does not otherwise characterize.

## What is not understood

Why training flips on some examples and not on others is not answered by any source. The source's own future work names the theory; the readings above are interpretations of its measurements. The smallest open piece is the connection to the one calculation the page has: the [[Ideal difficulty score]] theorem of [[weinshall2020theory]] orders examples by the loss of the optimal hypothesis and shows one step learns the easier first, but says nothing about flips during training, and nothing connects its score to the forgetting count of a trained network. The support-vector reading is testable — compute the maximum-margin solution of a pruned dataset and compare its support vectors with the forgetting order — and no source in this wiki has run it. The relation to the intrinsic dimension rests on the two datasets whose dimensions the source states.
