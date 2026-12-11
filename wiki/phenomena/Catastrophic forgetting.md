---
type: phenomenon
summary: "Learning a new task erases an old one."
home:
  - "[[Generalization]]"
  - "[[Phenomena]]"
prerequisites: ["[[Stochastic gradient descent (definition)]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> A network trained by stochastic gradient descent on one task, then on another, loses its performance on the first: the earlier task is erased as the later one is learned.

**Catastrophic forgetting** is the observation that a neural network trained on a sequence of tasks loses its performance on the earlier tasks as it learns the later ones. [[kirkpatrick2017overcoming]] term the phenomenon "catastrophic forgetting" and cite French, McCloskey and Cohen, McClelland et al. and Ratcliff for it in the connectionist literature; it matters because it blocks continual learning: a network that must be retrained from scratch on the whole of its data every time the data change cannot learn from a stream of tasks. The observation is old and robust — it appears in supervised classification and in reinforcement learning, on fully connected networks and on convolutional ones — but its general explanation and its smallest model are not settled: the sources offer a cause (the weights important for one task are changed to meet the objectives of the next) and several interventions that work, and none of these is a theory of why the erasure happens.

## The phenomenon

The observation is that training on a sequence of tasks erases the earlier ones. [[kirkpatrick2017overcoming]] state it in their introduction: the tendency for knowledge of a previously learnt task to be abruptly lost as information relevant to the current task is incorporated, occurring "specifically when the network is trained sequentially on multiple tasks because the weights in the network that are important for task A are changed to meet the objectives of task B" (Section 1 of the source). The second half of that sentence is the source's account of the cause; the first half is the observation, and it is the part this page states.

The experiment that shows it most plainly is a sequence of [[permuted MNIST]] tasks — the input pixels of all images shuffled by one fixed random permutation, each task as hard as MNIST but needing a different solution. A fully connected network trained on the sequence by plain stochastic gradient descent shows it: at the point at which training switches from the first task to the second, the performance on the second climbs while the performance on the first falls steeply, and the forgetting compounds with more training time and with the addition of further tasks. The source's own rendering of Figure 2A says the two directions the other way round — "the performance for task B falls rapidly, while for task A it climbs steeply" — against what its own account of the setting says (training on task A has stopped when training on task B begins); this page states the observation as [[zenke2017continual]] reports it, and flags the inversion where it quotes the source.

![[Sequential training with plain stochastic gradient descent forgets the earlier tasks]]

The same paper shows that standard regularization does not fix it. A fixed quadratic ($\ell_2$) constraint on every weight slows the degradation of the first task but does not prevent it, and the second cannot be learned properly, because the constraint protects all weights equally and leaves little spare capacity; and stochastic gradient descent with dropout regularization alone, the earlier standard approach, does not scale to many tasks.

![[Dropout regularization does not scale to many permuted MNIST tasks]]

The failure is not confined to classification. A [[Deep Q-network|deep Q network]] trained by plain gradient descent on sets of ten Atari 2600 games in randomized order never learns to play more than one game: the harm inflicted by forgetting the old games keeps its total human-normalized score below one, against a maximum of ten.

![[A deep Q network trained by plain gradient descent on Atari games in sequence learns at most one game]]

## The smallest model that shows it

No source isolates a minimal model in which the phenomenon appears, and the sources' explanations are statements about trained networks, not theorems. What the sources do fix is the smallest setting in which the erasure has been reported: a fully connected multilayer network with rectified linear units, trained on a sequence of [[permuted MNIST]] tasks by shuffling the data within each task and processing it in small batches ([[kirkpatrick2017overcoming]]); and a multi-layer perceptron with two hidden layers, trained on a split of the MNIST training set into tasks of consecutive digits, and on permuted MNIST, by the adaptive optimizer Adam ([[zenke2017continual]]). The erasure appears from the first switch onward and, in the supervised sources, compounds as tasks are added; in [[zenke2017continual]] the loss on the first task begins while the second is being trained.

Two of the sources' own measurements bear on what makes it worse or better. [[kirkpatrick2017overcoming]] measure the overlap of the Fisher information matrices of two tasks and find that similar tasks — a few pixels permuted — depend on similar sets of weights throughout the network, while dissimilar tasks — a large permutation — allocate separate capacity in the early layers, with the layers near the output still shared; the more different the tasks, the smaller the overlap. And the same paper finds that perturbing the weights of a single-game agent in the nullspace of the Fisher information hurts as much as perturbing along its inverse, which the authors read as over-confidence that the nullspace parameters are unimportant.

![[Perturbing the nullspace of the Fisher hurts a single-game agent as much as the inverse Fisher]]

The Fisher-overlap measurement says which sets of weights the two tasks depend on, and the perturbation measurement says that the estimate of their importance can be wrong; neither measures a minimal system that shows the erasure.

## Explanations

The sources give four accounts: the weights of one task are the weights of the next ([[kirkpatrick2017overcoming]]), interference between the tasks' weight sets ([[zenke2017continual]]), a property of the update rule that a penalty can remove ([[kirkpatrick2017overcoming]], [[zenke2017continual]]), and a property of what is stored ([[aljundi2019gradient]]). Each is tied below to the measurements its paper reports.

**The weights of one task are the weights of the next.** [[kirkpatrick2017overcoming]] attribute the erasure to the change of the weights that are important for the old task to meet the objectives of the new one, and ground their intervention in an over-parameterization argument: many settings of the weights give the same performance on a task, so there is likely to be a solution of the new task close to the old one, and a network can learn the new task while staying in the region of low error of the old. This is the account the sources state, and it is an empirical claim about trained networks, not a derivation: nothing in the sources proves that gradient-based training moves the important weights, or that the region of low error of the old task survives the training of the new one.

**The erasure is interference between the tasks' weight sets.** [[zenke2017continual]] measure the importance of a parameter toward past tasks as the path integral of its gradient against its parameter update, and show for a quadratic error function under batch gradient descent that this time-integrated quantity averages over initial conditions to one half the Hessian, and equals the diagonal Hessian up to a scale factor when the Hessian is diagonal or rank one; in the limit of small discrete-time learning rates the batch descent is described by a continuous-time differential equation, and with stochastic gradients the noise in the estimate makes the approximated importances typically overestimate the true value. On split CIFAR-10 the network with consolidation also generalizes better on the second task than the network without it, an effect the authors read as improved transfer. The analysis is for a quadratic and for batch descent, and the low-rank Hessian the authors call the interesting case for multitask learning is a property of the error function, not a measurement on a trained network.

**The erasure is a property of the update rule, and can be regularized away.** Both [[kirkpatrick2017overcoming]] and [[zenke2017continual]] penalize the change of each parameter by an amount proportional to its importance for the previous tasks — the first with the diagonal of the Fisher information, computed at the end of a task, the second with the path integral accumulated online — and both find that this largely removes the erasure on their benchmarks. [[zenke2017continual]] compare the two importance measures for a quadratic: the empirical Fisher yields a very similar formula to the path integral under gradient descent dynamics, but the two differ in an important way — for a quadratic the empirical Fisher at the minimum is $0$ while the path integral is proportional to the diagonal of the Hessian. These are interventions whose success is empirical; they do not establish that the penalty is the right one, and [[kirkpatrick2017overcoming]]'s own perturbation experiment suggests its estimate of parameter uncertainty can be wrong.

**Forgetting is a property of what is stored, not only of the weights.** [[aljundi2019gradient]] work in the online setting, where examples arrive one at a time with no task boundaries and no i.i.d. assumption, and find that the contents of the replay buffer decide how much is forgotten: with random selection the buffer at the end of a disjoint CIFAR-10 stream holds 24 samples from each of the first three tasks against 127 and 849 from the last two, and the accuracy on the early tasks is near zero. Their gradient-based selection, which maximizes the diversity of the buffer's gradients, keeps the accuracy on all tasks and matches or beats task-boundary methods. The setting the paper states has no task-boundary information and no i.i.d. assumption: the data stream is non-stationary, with no assumption on the distribution such as the i.i.d. hypothesis, and the paper's disjoint MNIST and disjoint CIFAR-10 benchmarks are fixed sequences of five tasks streamed in order.

What would tell these apart: the interference account predicts that the erasure is worst when the tasks' important weights overlap, which the Fisher-overlap measurement of [[kirkpatrick2017overcoming]] bears on; the path-integral account predicts that the two importance measures agree, which the quadratic analysis of [[zenke2017continual]] shows under its assumptions; and the storage account predicts that the choice of replayed samples matters even when the parameters are free to move, which [[aljundi2019gradient]] shows in the online setting. None of the sources runs these predictions as controlled tests against each other.

## How robust is it?

The observation holds across the settings its sources report, with qualifications that matter.

- **The tasks.** The erasure is reported on [[permuted MNIST]] tasks in both classification sources ([[kirkpatrick2017overcoming]], [[zenke2017continual]]) and on disjoint task splits — split MNIST and split CIFAR-10 in the second, disjoint MNIST and disjoint CIFAR-10 in the third — and on Atari 2600 games in the first. It is reported on tasks that share their output space and on tasks that do not, and on similar and on dissimilar tasks.
- **The model.** A fully connected multilayer network with rectified linear units in [[kirkpatrick2017overcoming]], a multi-layer perceptron and a convolutional network in [[zenke2017continual]], a two-layer network and a ResNet-18 in [[aljundi2019gradient]], and a deep Q network in the reinforcement-learning experiment of the first. None of the sources reports the phenomenon on an architecture other than the ones it used, and none tests whether the architecture matters.
- **The optimizer.** Plain stochastic gradient descent in the permuted-MNIST experiment of [[kirkpatrick2017overcoming]] and in the online experiments of [[aljundi2019gradient]]; Double Q-learning with RMSProp in the Atari experiment of the first; the adaptive optimizer Adam in [[zenke2017continual]], with its state reset between tasks on split MNIST and kept between tasks on permuted MNIST. The erasure appears under all of them.
- **The setting.** The task-incremental setting, with a fixed sequence of tasks and no further training on an old task, in the MNIST experiments of the first two sources; a randomized order of the ten games, with returns to the same games several times, in the Atari experiment of the first; the online setting, with one example at a time, no task boundaries and no i.i.d. assumption, in the third. The third reports that its accuracies might appear lower than state-of-the-art numbers because of the strict online setting — the shared head and, more importantly, no information of the task boundary — and its baseline of random buffer selection shows the difficulty of that setting.
- **The mitigation.** The interventions of the sources work on their benchmarks: elastic weight consolidation and synaptic consolidation on the MNIST and CIFAR-10 benchmarks, gradient-based buffer selection in the online setting. The first source reports that its elastic weight consolidation agent on Atari does not reach the score that ten separately trained agents would, and that its perturbation experiment suggests the implementation under-estimates parameter uncertainty; the second reports that its consolidation strength is a hyperparameter tuned per benchmark.

## What is not understood

- **Why the erasure happens.** None of the sources derives the phenomenon from properties of the architecture, the data or the optimizer. The account they state — that the weights important for one task are changed to meet the objectives of the next — is an empirical claim about trained networks, and no source proves it or shows that it fails.
- **What the smallest model is.** No source isolates a minimal system in which the erasure appears. The smallest settings the sources report are fully trained networks on benchmark sequences ([[kirkpatrick2017overcoming]], [[zenke2017continual]]), and the quadratic analysis of [[zenke2017continual]] is about the importance measure, not about the phenomenon.
- **Whether the interventions are optimal or necessary.** The penalties of [[kirkpatrick2017overcoming]] and [[zenke2017continual]] work on their benchmarks, and [[kirkpatrick2017overcoming]]'s own measurement suggests the Fisher-based estimate can be wrong; none of the sources says that the penalty is the right one, and the quadratic analysis of [[zenke2017continual]] holds for a quadratic error function and batch descent only.
- **What the phenomenon says about learning in general.** The sources connect the failure to continual learning in biological and artificial systems, and [[kirkpatrick2017overcoming]] draws parallels with neurobiological models of synaptic consolidation; none proves that the phenomenon reflects a general property of learning, as opposed to a property of gradient-based training on these benchmarks.

## See also

- [[Permuted MNIST]], the benchmark on which the phenomenon is most often shown.
- [[Linear mode connectivity]], for the low-loss paths between the solutions of different tasks, which bear on whether the old solution survives the learning of the new.
- [[Hessian spectrum]], for the curvature that the importance measures of [[zenke2017continual]] estimate.
