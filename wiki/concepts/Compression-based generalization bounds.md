---
type: concept
summary: Bounds on the test error of a model from a short description of it, either a few training examples from which it is reconstructed or a code for a classifier fixed before the sample.
home: "[[Generalization]]"
prerequisites: ["[[Generalization gap (definition)]]", "[[VC dimension (definition)]]"]
frameworks: ["[[PAC-Bayes bounds]]", "[[Minimum description length]]"]
models: []
architectures: []
explains: []
status: partial
review: draft
---

> [!claim]
> A model whose description is short has a test error bounded by its training error plus a term that is set by the length of that description and falls as the training set grows, whether the description is a few of the training examples from which the model is reconstructed or a short code that describes it.

**Compression-based generalization bounds** bound the error of a model on new data by the length of a description of the model rather than by the number of parameters of a class that contains it. The description is read in one of two ways. In a **sample compression scheme**, a learner compresses the training sample to a few of its examples and a short side message, and reconstructs a hypothesis from them; the number of possible subsamples and messages is the complexity term. In **output compression**, a classifier trained with arbitrarily many parameters is shown to agree on the training sample, to within a tolerance, with a member of a class of few discrete parameters, or its weights are encoded by a code whose length becomes the complexity term of a [[PAC-Bayes bounds|PAC-Bayes bound]]. The first form is the older one: [[moran2015sample]] restate the scheme of Littlestone and Warmuth and the theorem that it gives a PAC learner. The second is the form in which the bounds have been computed for trained networks, and [[Compression bounds]] treats it in detail.

## Intuition

The sample-compression and output-compression bounds rest on a union bound over descriptions. In the simplest case the learner returns a model chosen from $N$ models, each fixed before the sample is seen. For a fixed description, a model whose error exceeds $\varepsilon$ agrees with the labels of $n$ independent examples with probability below $(1-\varepsilon)^n$. A union bound over the $N$ descriptions puts the probability that any of them fits the sample while erring more than $\varepsilon$ below $N(1-\varepsilon)^n$, and setting this to $\delta$ gives an error of order

$$\frac{\log N + \log(1/\delta)}{n} .$$

The two forms differ in what a description is. In a sample compression scheme it is the subset of at most $k$ examples that the compression keeps, together with the side message. The subset is chosen after the sample is seen, but the reconstruction map is fixed, so for a fixed subset the hypothesis it returns is independent of the labels outside the subset. There are at most $|\mathcal{J}| \sum_{j=0}^{k} \binom{n}{j}$ descriptions, and the union bound over them gives a term of order $(k \log_2(n/k) + \log_2|\mathcal{J}| + \log_2(1/\delta))/n$. In output compression the description is a parameter set of a class of $r^q$ members, fixed before the sample; the compressed classifier must agree with the trained one on every training example to within $\gamma$, so its training error is at most the margin error of the trained classifier at margin $\gamma$, and the union bound over the $r^q$ sets gives the term $\sqrt{q \log r / n}$. A code gives the same complexity term through a prior: short codes receive more prior probability, and the divergence of a point mass at the compressed model from that prior is bounded in terms of its code length, so the code length plays the part of $\log N$. [[zhou2019imagenet]] say that the code-based bound can also be obtained as a weighted union bound, and they embed it in a PAC-Bayes bound.

## The smallest model that shows it

Take a finite concept class of $N$ hypotheses, and the scheme that keeps no example at all: the compression sends the index of one hypothesis as its side information, so the kernel size is zero and the size of the scheme is $\beta = \log_2 N$. The theorem on sample compression then says that a sample of size

$$n \ge \frac{8\left(\log_2 N \cdot \log_2(2/\varepsilon) + \log_2(1/\delta)\right)}{\varepsilon}$$

is enough for error at most $\varepsilon$. For $N = 2^{20}$, $\varepsilon = 0.1$ and $\delta = 0.05$ the right-hand side is about $7.3 \times 10^{3}$ examples. This is the argument of the previous section with nothing else in it: the learner chooses one of $2^{20}$ hypotheses, and that choice is the whole description.

The output-compression bound is the same count with the class fixed in advance instead of the description chosen from the sample. A class of $q$ parameters, each taking at most $r$ discrete values, has $r^q$ members, and the term is of order $\sqrt{q \log r / n}$. No part of the sample is kept; instead, the compressed member must agree with the trained classifier on all $n$ training examples to within $\gamma$ for the bound to apply.

> [!notation]
> - $N$ — the number of hypotheses of a finite concept class.

## Formal statement

The first form is stated for a learner that compresses the sample. The definition fixes what a description is and what it must reproduce.

![[Sample compression scheme]]

The theorem turns a scheme of size $\beta$ into a PAC learner: the complexity term counts the examples that the compression keeps and the side message, and not the number of parameters of the hypothesis.

![[A sample compression scheme of size k is a PAC learner]]

The second form does not compress the sample. It asks that the trained classifier agree, on the training sample, to within a tolerance $\gamma$, with a member of a class that has few discrete parameters, and bounds the error of that member. The property that the trained classifier must have is the following.

![[Compressible classifier]]

The bound is then a union bound over the parameter sets of the class, and it holds for the compressed member and not for the trained classifier.

![[A compressible classifier generalizes]]

A code gives the same complexity term through a PAC-Bayes bound. The next theorem says that the divergence of a point mass at a compressed model from the prior induced by a code is at most the code length times $\log 2$, minus the logarithm of the weight that the code length is given, so that the code length can be read as the complexity term of the bound.

![[A model's code length bounds its divergence from a prior]]

Applied to a network whose weights are pruned and quantized, the effective compressed size — the code length plus a correction from the neighbouring estimators, which is negative here — is small enough that the bound is below the error of random guessing on ImageNet.

![[A compressed model has a non-vacuous test error bound on ImageNet]]

The same route reaches language models, where the loss is unbounded and is made bounded by prediction smoothing, and where the model is trained through a low-dimensional parameterization so that it compresses.

![[The test loss of a language model is bounded by its empirical loss and its compressed size]]

## Evidence and limits

The two forms bound different objects. A sample compression scheme is itself the learner, so [[A sample compression scheme of size k is a PAC learner]] bounds the error of the hypothesis that the learner returns; there is no gap between the model that is described and the model that is used. The output-compression bound bounds the compressed classifier, and [[arora2018stronger]] say in the remark after their theorem that a bound on the trained classifier itself would need the compressibility to hold on the whole input domain rather than on the training sample, which they leave for future work. The same remark applies to the PAC-Bayes form, whose bound is on a stochastic version of the compressed model.

The size of the description decides whether the bound is worth anything. [[moran2015sample]] construct a sample compression scheme of size exponential in the VC dimension for every class of finite VC dimension, so the bound that this scheme gives is vacuous unless the sample is exponential in the VC dimension, and the question whether every class has a scheme of size linear in the VC dimension is open. For output compression the compressed size must be small against the sample size, and it is measured rather than proved: [[zhou2019imagenet]] prune and quantize a trained network and read the size of the resulting code, and the bound they obtain for an ImageNet classifier is below $96.5\%$ top-1 error, which is below the $99.9\%$ error of random guessing on 1000 classes but far above the $35\%$ top-1 training error of the stochastic compressed model that the bound is computed for. [[lotfi2024languagemodels]] report that quantization and arithmetic coding alone, without LoRA or subspace training, give vacuous bounds, and that the uncompressed model, which has the best validation performance, gets a vacuous bound.

These are upper bounds: they say that a model with a short description has small error, and not that a model with small error has a short description. [[zhou2019imagenet]] add a result in the other direction, that an estimator which overfits has entropy bounded below in terms of its expected degree of overfitting, so that for a fixed compression scheme a model that overfits cannot be compressed much; they also observe that networks trained on more randomly relabelled CIFAR-10 labels need more bits to describe. What they do show is that the size of a description can be far below the number of parameters, which is why they are not vacuous where parameter counting is.

## Relation to other ideas

Compression-based bounds sit between the capacity bounds and the algorithm-dependent bounds of the hub [[Generalization]].

- [[Compression bounds]] is the page on the second form: it computes the code length of a trained network, shows how the prior is built from a code, and reports the numerical bounds for ImageNet classifiers and language models.
- [[Uniform convergence]] bounds the gap over a whole class fixed before the data is seen. [[arora2018stronger]] describe their framework as stepping away from it: they fix no class that contains the trained network, and count a description of that network alone, with the compressed class used only for the union bound.
- [[PAC-Bayes bounds]] bound the error of a distribution over hypotheses by its divergence from a prior. The code of [[A model's code length bounds its divergence from a prior]] is a way of choosing that prior so that the divergence is at most the code length times $\log 2$, minus the logarithm of the weight that the code length is given.
- [[Minimum description length]] uses the same code length as a criterion for choosing a model; a compression bound uses it as a complexity term in a bound on the risk, without choosing the model by it.
- [[Algorithmic stability]] bounds the gap by how much the output of the algorithm changes when one training example changes. A compression bound charges the output for the length of its description.
- [[Information-theoretic generalization bounds]] bound the gap by the mutual information between the sample and the output of the algorithm. A compression bound charges the output for a fixed code, and an information bound charges it for what it reveals about the particular sample.
- [[VC dimension (definition)]] bounds the size of a sample compression scheme that a class admits: the exponential scheme of [[moran2015sample]] is stated in terms of it, and the question of a linear-size scheme is open.
