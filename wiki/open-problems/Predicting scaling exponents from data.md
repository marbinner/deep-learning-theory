---
type: open-problem
summary: "Deriving the exponents of neural scaling laws for real tasks from measurable properties of the data."
home: "[[Open problems]]"
prerequisites: ["[[Neural scaling laws]]", "[[Theory of neural scaling laws]]", "[[Intrinsic dimension (definition)]]"]
status: open
review: draft
---

> [!open]
> Four properties of the data have been proposed to set the exponent of a neural scaling law: the intrinsic dimension of the data manifold, the decay of a kernel spectrum, the frequencies of the parts of the task and, for text, the decay of entropies and correlations. Each gives the exponent in a setting that can be calculated. No cited paper proves it for a deep network trained on a real task, and one line of work argues that in training time the exponent does not depend on the data.

The loss of a trained network falls as [[Power-law scaling of the test loss|a power law]] in the number of parameters $p$, in the size $n$ of the training set and in the compute spent on training ([[Neural scaling laws]]). The exponents are not universal: the one that is set by the data changes when the input distribution changes, and the one of the approach to a limit does not ([[bahri2024explaining]], Sections 3.3 and 3.2). A theory of the phenomenon has two jobs, to say why the loss is a power law at all and to say what sets the exponent. The first job is the subject of [[Theory of neural scaling laws]]; this page is about the second, for the tasks and data sets on which the laws are measured.

The question matters because a predicted exponent turns a scaling law into an extrapolation: the loss at a scale that has not been reached would follow from a property of the data that can be measured at a small scale, without training a family of models of increasing size. The older proposals name two such properties, the intrinsic dimension of the data manifold ([[sharma2020neural]]) and the decay of the spectrum of a kernel associated with the data ([[bahri2024explaining]]). Newer ones name the frequencies of the classes to be learned ([[tsiolis2026sgd]]) or the weights of the directions on which the target depends ([[defilippis2026optimal]], [[ren2025emergence]], [[benarous2025learning]]) and two power laws of text ([[cagnetta2026deriving]]). [[bahri2024explaining]] give the exponent exactly in a model that is linear in its features and as a bound for any interpolating Lipschitz model; [[sharma2020neural]] give it as an approximation argument that a trained network is assumed to attain.

## The question

The question is a function from the data distribution and the task to the exponent. Stated so that an answer could be recognized: a solution gives, for a task whose inputs are drawn from a distribution $\mathcal{D}$ and whose labels are given by a target $f^\star$, a quantity computed from $\mathcal{D}$ and $f^\star$ without training the model family, whose value is the exponent $\alpha$ with which the risk falls in the number of parameters or of training examples over the range in which the law holds. The quantity has to be measurable, its estimate has to come with an error, and the exponent it predicts has to be compared with an exponent measured on a task that was not used to construct the prediction.

> [!notation]
> - $\alpha$ — the scaling exponent: the risk falls as the size to the power $-\alpha$. Statements shown on this page use the letter for the exponent of the class frequencies too, and say so.
> - $\gamma$ — the exponent with which the weights of the directions of a target fall with their rank. The statement on the statistics of text uses the letter for the decay of entropies.

The sharpest published statement of an answer is the conjecture of [[sharma2020neural]], which names the intrinsic dimension of the data manifold and predicts an exponent of about four over it, or larger.

![[The model-size scaling exponent is at least four over the intrinsic dimension of the data manifold]]

The conjecture is stated for the number of parameters, a squared loss and a network of rectified linear units; the paper states the same bound for a cross-entropy or KL loss, and it does not state it for the exponent in the dataset size, for which it reports that the measured exponents are often close to the model-size ones and suggests that dataset scaling be understood as interpolation on the data manifold (Section 5). The other proposal, of [[bahri2024explaining]], is not a single inequality but a taxonomy: one regime in which the exponent is one and does not depend on the data, and one in which it is set by the data through the spectrum of a kernel.

## What is known

### One exponent is known and is not a property of the data

When the dataset size is grown at a fixed model size, the loss approaches its limit with a correction of order one over the dataset size; when the width is grown, with a correction of order one over the width. This is the variance-limited regime, and its exponent is one in the dataset size and in the width. For the number of parameters of a deep network the correction is of order $p^{-1/2}$, not $p^{-1}$.

![[Variance-limited scaling follows from concentration of the network output]]

The theorem needs only that the output of the trained network concentrate and that the loss be smooth; it says nothing about the data. [[bahri2024explaining]] report the exponent one across data sets, architectures, batch sizes and losses (Section 3.2). This is a case in which the exponent is predicted, but it is the exponent of the approach to a limit and not the exponent of the resolution-limited regime in which the data decide.

### The resolution-limited exponent is set by the data

When one size is effectively infinite, the other limits the loss, and the exponent depends on the data. The first result is a bound for any model that interpolates its training data and is Lipschitz, with a Lipschitz target and a Lipschitz loss, on data drawn from a compact manifold.

![[Resolution-limited scaling with dataset size]]

The bound is $O(n^{-1/d})$ in the dataset size, where $d$ is the dimension of the manifold, and there is a companion bound $O(p^{-1/d})$ in the number of parameters. The paper argues that the bound is generically attained with an exponent at least twice as large (Section 2.2.3), but what is proved is a bound: the constant and the exact rate of a trained network are not.

In the model that can be solved exactly the exponent is identified: a linear model built from random features has a loss whose exponent is the decay exponent of the kernel spectrum.

![[The kernel spectrum sets the resolution-limited exponent]]

The two sizes share the exponent in that model, and the paper calls the relation between them a duality (Section 2.4). The bridge from the kernel to the manifold is a classical bound on the spectrum of a smooth kernel.

![[A smooth kernel on a d-dimensional manifold has a spectrum bounded above the power 1 plus t over d]]

A kernel that is $t$ times continuously differentiable on a $d$-dimensional space has eigenvalues that decay at least as fast as $i^{-(1+t/d)}$, so a spectrum that saturates the bound gives an exponent proportional to $1/d$. The step from the bound to the exponent assumes saturation; the paper says this is the generic case and does not prove it.

### The dimension of the data manifold as the property

The proposal that makes the dimension the measurable property begins with an approximation argument. A piecewise-linear fit of a smooth function on a $d$-dimensional set has a squared error that falls as the fourth power of the cell side, and a fit with $p$ pieces has cells of side $p^{-1/d}$.

![[Piecewise-linear approximation on a d-dimensional manifold gives a model-size exponent of four over d]]

The calculation gives $4/d$, and the paper extends it to networks with rectified linear units, which produce piecewise-linear functions, as a conjecture: the step from the best approximation with $p$ pieces to a network trained with $p$ parameters is not proved. The empirical test is in teacher-student models, where the dimension can be dialled by the number of input features of the teacher.

![[The model-size exponent of teacher-student models matches the measured intrinsic dimension]]

In those experiments the inverse exponent tracks the measured intrinsic dimension, for both squared-error and cross-entropy losses. The paper also tests the relation on simple CNNs trained on CIFAR-10, where it says the results match the prediction quite well ([[sharma2020neural]], Section 3.3), and on GPT-type language models, where the inequality holds but far from equality: the measured intrinsic dimension is at least $90$ while four over the exponent is about $53$ ([[sharma2020neural]], Section 3.4). The paper says it does not know whether the gap for language models comes from the structure of the transformer, from the data manifold itself, or from an oversimplification of the theory, among other possibilities ([[sharma2020neural]], Section 3.4). ([[bahri2024explaining]] test the relation on a four hidden layer convolutional network and a Wide ResNet on standard datasets and say the relationship there is less clear (Figure 1b, Section 3.3).)

### The frequencies of the parts of the task

A task can consist of many parts that are learned one after another. The exponent is then set by how fast the importance of the parts falls. Several solvable models prove this. In the first the parts are the classes of a classification task, and the law is one in training time.

![[The cross-entropy of softmax regression on power-law classes falls as a power of time until a time set by the noise]]

[[One-pass SGD follows the power-law cross-entropy curve of gradient flow at a small learning rate|One-pass SGD]] follows the same law in the number of examples. In the second model the parts are the directions of a target that is a sum of functions of one direction each, and the law is one in the number of samples.

![[The optimal recovery error of a scale-free target falls as a power of the sample size and then as one over it]]

This is a limit for every method. [[A two-layer network with a spectral first layer and a ridge readout predicts at the optimal recovery rate|A two-layer network with a spectral first layer]] reaches the same rate, so the exponent is that of a model which learns features.

In a third group of models, a two-layer network finds the directions by online SGD, and the exponent is that of the training itself.

![[The risk of online SGD on a power-law sum of even functions falls as a power of the number of steps until the width stops it]]

The exponent in the number of steps is $(2\gamma - 1)/\gamma$ if the weights of the directions fall as $k^{-\gamma}$. [[Gradient flow on a quadratic network learns the directions of a wide teacher at times inverse to their weights|Quadratic networks under gradient flow]] have the same exponent. The exponent in the number of examples is another one if the learning rate may depend on that number: it is $1 - 1/(2\gamma)$ ([[With a learning rate set by the sample size, the risk of online SGD on a power-law sum falls as a power of the samples]]), which is also the exponent of the smallest possible error for a neighbouring target. A prediction therefore has to name the learning rate as well as the data.

In all these models the property of the data is a number that could be measured, the exponent of the class frequencies or of the weights of the directions. None of the papers measures it on a real task and predicts a loss curve from it. On frozen features of ImageNet with power-law class frequencies, the learning time of a class grows somewhat faster than the inverse of its frequency ([[tsiolis2026sgd]], Appendix F).

### The statistics of a text

For language models the proposed property is a pair of exponents that can be measured on the training text: how fast the entropy of the next token falls with the length of the context, and how fast the correlation between two tokens falls with their distance.

![[The dataset exponent of a language model is the entropy-decay exponent over twice the correlation-decay exponent]]

The derivation assumes that a model uses a distance as soon as its correlation can be told from sampling noise. The prediction was then compared with the loss of small transformers.

![[The dataset exponents of small transformers on TinyStories and WikiText match the prediction from text statistics]]

This is the closest that the cited papers come to the question of this page: a number for a real text that is computed apart from the slope with which it is compared. Two things are missing. The entropies cannot be counted, so their exponent is measured with the transformer that was trained on the most data, and the prediction is not made before the models are trained. And the test covers contexts of a few tens of tokens.

### Whole learning curves of kernels

For kernel regression on images, a covariance matrix and the Hermite coefficients of the target are enough to predict the whole learning curve ([[Learning curves of kernel regression on image data follow from the covariance and a Hermite decomposition of the target]]). The source predicts curves and does not derive an exponent. The result is about a fixed kernel and needs the labels of many images.

### An exponent that does not depend on the data

[[liu2026emergent]] argue that the loss falls as the inverse cube root of the training time whenever a softmax has to become almost one-hot, for any data with near ties ([[The loss of a growing softmax falls as the inverse cube root of training time]]). The argument is heuristic. For checkpoints of Pythia and OLMo-2 models they find [[The loss of Pythia and OLMo-2 models above a fitted floor falls with an exponent near one third in training time|exponents near one third]] after subtracting a fitted floor. If this is the mechanism in language models, there is no exponent to predict from the text in this regime, and the data would set only the floor and the prefactor.

## What a solution would have to show

A solution has to supply four things that the results above do not.

**A definition of the data manifold that is a property of the data.** [[bahri2024explaining]] state that a precise definition of the data manifold is lacking and that they use imperfect proxies, such as the nearest-neighbour distances of the final embedding layer of a trained network (Section 4.1). [[sharma2020neural]] measure the intrinsic dimension from the activations of a trained network, and say that the data manifold is a feature of the dataset and the task and may depend on the model that learns it (Section 2.2). The source says that the theory would be tautological for real-world data if the dimension could not be measured independently, and its independent measurement is the one taken from the activations of a trained network (Section 2.3). A solution would have to give a definition available before the model family is trained, or show that this estimate is the right quantity and say how it is to be measured.

**The step from a bound or an approximation to the exponent of a trained network.** The bounds of [[bahri2024explaining]] are $O(n^{-1/d})$ and $O(p^{-1/d})$, and the paper argues that they are generically attained; the approximation of [[sharma2020neural]] is for the best piecewise-linear fit. Neither is a theorem about the loss that training reaches. A solution would have to show that the trained network attains the rate, with the constant, or give the correction that the bound leaves out.

**The exponent for a network that learns features.** The exact derivation of [[bahri2024explaining]] is for a model that is linear in its features, which describes a network only in the large-width limit; the paper says that the kernels of finite networks evolve during training and lists the effects of feature learning as future work (Sections 2.3 and 4). The approximation argument of [[sharma2020neural]] is about the capacity of a piecewise-linear function and does not model the features that training selects either. The newer solvable models go part of the way. The network of [[defilippis2026optimal]] learns its directions from the data, but by an eigenvector computation. The classifier of [[tsiolis2026sgd]] is trained by SGD, but on given features. The two-layer networks of [[ren2025emergence]] and [[benarous2025learning]] learn their directions by SGD, and their exponents are proved. The proofs use that the directions are orthogonal, that the inputs are Gaussian with no preferred direction, and that each unit applies the function that the target is made of. A solution would have to do without these three, for a deep network trained by gradient descent whose kernel moves, or show that the exponent does not depend on the movement.

**A test that separates the proposals.** The prediction from the statistics of text and the exponent of one third are both reported to agree with language models. The first is an exponent in the amount of data, of a loss from which no floor is subtracted, for models trained to their best loss. The second is an exponent in training time, of a loss above a fitted floor. [[liu2026emergent]] carry it over to the amount of data for runs that use every example once, and compare it with the exponents of 0.28 to 0.37 that others fitted to the Chinchilla data (Section 5). The measurements therefore do not decide between the two. A solution would have to say which variable and which treatment of the floor a prediction is for, and then change the data and see whether the exponent follows.

A solution that supplies all four would also have to say when the dataset-size and model-size exponents differ. The linear model of [[bahri2024explaining]] ties them together by a duality, and [[sharma2020neural]] reports that measured dataset exponents are often close to model exponents but does not derive that (Section 5).

## Approaches tried

**The dimension of the data manifold** ([[sharma2020neural]]) goes furthest in turning a property of the data into a number. It gives a calculation for a piecewise-linear fit, a conjecture for networks, and a test in teacher-student models in which the dimension is dialled and the exponent measured; it also reports the relation on CNNs and on GPT-type models. It stopped at the step from the approximation to the trained network, which is conjectural, at an intrinsic dimension estimated from the activations of the trained model, and at language models, where the measured dimension is far above four over the exponent and the authors say the cause is unknown.

**The kernel spectrum and the smooth manifold** ([[bahri2024explaining]]) goes furthest in deriving the exponent exactly. It derives all four regimes in random-feature teacher-student models, where the exponent is the decay exponent of the kernel spectrum; it proves the variance-limited exponent one under concentration and smoothness; it proves the resolution-limited bounds for any interpolating Lipschitz model on a manifold; and it connects the kernel to the manifold through the spectrum bound for smooth kernels. It stopped at models that are linear in their features, at bounds that are estimates only by an argument, at a data manifold with no precise definition, and at the hierarchy between the two sizes without which the predicted scaling breaks down (Section 4.1).

**Learning the parts one after another** ([[tsiolis2026sgd]], [[defilippis2026optimal]], [[ren2025emergence]], [[benarous2025learning]]) goes furthest in proving an exponent together with the course of learning behind it. The first paper covers gradient flow and one-pass SGD of a linear classifier, and the second the optimal error and an algorithm that reaches it. The last two cover online training of two-layer networks from a random start until all directions that the width can hold are learned. All of them stop at data in which the parts are orthogonal and their power law is given.

**The statistics of text** ([[cagnetta2026deriving]]) goes furthest in making a number for a real data set. It stopped at a heuristic derivation, at an input that comes from trained models, and at two small corpora with short horizons.

No cited source proves the exponent of a real task from a property of its data and then checks the prediction on a task that was not used to make it. That is what the page is open on.
