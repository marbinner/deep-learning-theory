---
type: concept
summary: "Bounds on the test error of a model in terms of the number of bits needed to describe it, which are non-vacuous for trained networks that compress well."
home: "[[Generalization]]"
prerequisites: ["[[Generalization gap (definition)]]", "[[Kullback-Leibler divergence]]"]
frameworks: ["[[PAC-Bayes bounds]]", "[[Minimum description length]]"]
models: []
architectures: []
explains: []
status: partial
review: draft
---

> [!claim]
> If a classifier agrees on the training sample, to within $\gamma$, with a member of a class that can be described in few bits, then that member has test error at most the classifier's margin training error at margin $\gamma$ plus a term that grows as the square root of the number of those bits divided by the number of training examples.

**Compression bounds** bound the error of a model on new data by its error on the training data plus a term that grows with the length of a description of the model and falls with the number of training examples. They are a route to generalization bounds that counts the bits of one trained model rather than the parameters of a class that contains it, and they are the source of the first bounds that are numerically non-vacuous for ImageNet classifiers and for language models. The idea has two forms on this page. In the first, [[arora2018stronger]] suppose that the trained classifier agrees on every training example, to within a tolerance $\gamma$, with a member of a class of classifiers that has few discrete parameters, and bound the test error of that member by the trained classifier's margin error on the training data at margin $\gamma$ plus a term of order the square root of the number of bits divided by the sample size. In the second, [[zhou2019imagenet]] and [[lotfi2022compression]] encode the network with a compression scheme and read the code length as the complexity term of a [[PAC-Bayes bounds|PAC-Bayes bound]]. Both forms bound a compressed model, or a randomized version of it, and not the network that training returns.

## Intuition

The argument is a counting argument on the compressed class. Suppose that every member of the compressed class is described by $q$ parameters, each of which takes at most $r$ values, so that the class has at most $r^q$ members. A union bound over the class then costs $\log(r^q) = q \log r$ nats, and a Chernoff bound turns that into a bound of order $\sqrt{q \log r / n}$ on the gap between the training and the test error of every member at once. The trained classifier can have far more parameters than the compressed one; the bound counts only the description of the compressed member.

What makes this more than a restatement of parameter counting is that the compressed class need not contain the trained network. It may be chosen with the help of a string fixed before the sample, and the theorem needs only that some member of it agrees with the trained network on the sample. So the complexity that enters the bound is the effective size of one trained network, not the size of a hypothesis class that has to contain every network training could return. This is the sense in which [[arora2018stronger]] describe their framework as stepping away from [[Uniform convergence|uniform convergence]]: they fix no class that contains $f$, and use the class only for the compression.

The second form makes the same idea probabilistic. A code assigns a probability to each model, short codes getting more probability, and the divergence of a point mass at the compressed model from that prior is at most its code length in bits times $\log 2$, minus the logarithm of the probability mass that the code assigns to that length. This is the Occam prior of [[Minimum description length]]: the model with the shortest description is the one the prior favours, and a PAC-Bayes bound converts the divergence into a bound on the risk.

## The smallest model that shows it

Take a binary classifier whose score is a linear function of $d$ inputs, and suppose that a compression of it keeps $k$ of the $d$ weights and stores each kept weight with $\kappa$ bits. The compressed class then has $q = k$ parameters, each with $r = 2^{\kappa}$ values, and the complexity term of [[A compressible classifier generalizes]] is of order

$$\sqrt{\frac{k\, \kappa}{n}} ,$$

against the $\sqrt{d\, \kappa / n}$ that counting every weight would give. With $n = 10^4$ training examples and a description of $k\, \kappa = 10^4$ bits, the term is of order one; a description of $10^2$ bits gives a term of order $0.1$. The saving is entirely in the number of bits of the description, and it is why a network with more parameters than examples can have a bound that is not vacuous.

> [!notation]
> - $\kappa$ — the number of bits with which one kept weight is stored.

The theorem does not say how to find the compression. [[arora2018stronger]] obtain it from properties of the trained network: if noise injected at a layer is attenuated as it propagates to the higher layers, a randomized projection of each layer's weights reproduces the output of the network on the training sample, and the number of projected weights is governed by the noise-stability properties of the layers. [[zhou2019imagenet]] instead apply an off-the-shelf compression algorithm — [[Pruning and quantization compression|pruning followed by quantization]] — to the trained network and measure the length of the resulting code, without a theorem that the code is short.

## Formal statement

The first ingredient is the property that the compression framework is stated for: a classifier is compressible when a member of a simpler class agrees with it on every training example, to within a tolerance $\gamma$.

![[Compressible classifier]]

The theorem turns that property into a bound on the error of the compressed classifier. The bound is on $g_z$ and not on $f$: the compression is required only on the training sample.

![[A compressible classifier generalizes]]

The second form of the bound needs a prior built from a code. The theorem below says that the divergence of a point mass at a compressed model from that prior is at most the code length, so that a PAC-Bayes bound applied to the same prior has the code length as its complexity term.

![[A model's code length bounds its divergence from a prior]]

Applied to a pruned and quantized network, this gives the first non-vacuous bound that the source reports for an ImageNet classifier, which is an observation about one compressed model rather than a theorem about a class.

![[A compressed model has a non-vacuous test error bound on ImageNet]]

The same route gives non-vacuous bounds for language models, where the objective is the unbounded bits-per-dimension loss and the models reach nearly a billion parameters. The finite-hypothesis bound below is the form the compression bound takes there, after the loss is made bounded by prediction smoothing and the code length is read as a prior.

![[The test loss of a language model is bounded by its empirical loss and its compressed size]]

## Evidence and limits

Most of the bounds are about a compressed model or a randomized version of it, and the gap between that model and the trained one is not bounded by them. [[arora2018stronger]] say in the remark after their theorem that closing the gap would need the compressibility to hold on the whole input domain rather than on the training sample, and leave it for future work. The compression is not free either: pruning and quantization change the predictions, and [[zhou2019imagenet]] reports the validation accuracy of the pruned model.

The numbers are non-vacuous but far from the test error. On ImageNet the bound of [[A compressed model has a non-vacuous test error bound on ImageNet]] is below $96.5\%$ at $95\%$ confidence, which is below the $99.9\%$ error of random guessing on 1000 classes, while the source reports a top-1 validation accuracy of $60\%$ for the pruned model before the noise is added. [[zhou2019imagenet]] say that a network trained on ImageNet to $90\%$ training and $70\%$ testing accuracy, compressed to an effective size of $30$ KiB — an order of magnitude smaller than the $350$ KiB it achieves — would give a sharp bound, and that non-vacuous bounds for AlexNet and VGG-16 are out of reach of its compression methods.

For the bound to be useful the model has to compress, and the two papers that reach the smallest sizes train for it: [[lotfi2022compression]] and [[lotfi2024languagemodels]] train in a low-dimensional subspace and quantize, so that the model is compressible by construction; [[lotfi2024languagemodels]] reports that quantization and arithmetic coding alone, without the subspace and low-rank structure imposed during training, leave the bounds vacuous, and that the uncompressed model with the best validation performance gives vacuous bounds. A model that cannot be described in few bits gets no useful bound from this route.

What the bounds do not say is that compressibility is necessary for generalization. [[zhou2019imagenet]] frame their result as evidence that compressibility tracks the structure in the data, and the papers compute bounds for models that compress; none of them shows that every model which generalizes compresses well.

## Relation to other ideas

Compression bounds sit between the classical capacity bounds and the algorithm-dependent bounds on the hub [[Generalization]].

- [[Uniform convergence]] bounds the gap over a whole class fixed before the data is seen. A compression bound fixes no class that has to contain the trained network: it bounds the error of a member, chosen with the help of the sample, of a class fixed before the sample is seen, and the class may be as large as the number of codes of the compressed model.
- [[PAC-Bayes bounds]] bound the error of a distribution over hypotheses by its divergence from a prior. The compression bound of [[zhou2019imagenet]] is a PAC-Bayes bound with a prior chosen from a code, and [[A model's code length bounds its divergence from a prior]] is the step that identifies the divergence with the code length.
- [[Minimum description length]] is the older principle that the best model is the one that describes the data most briefly. A compression bound uses the same code length, but as a complexity term in a bound on the risk rather than as a criterion for choosing a model.
- [[Norm-based generalization bounds]] measure the capacity of a network by products of norms of its weights. [[arora2018stronger]] show that their framework recovers one of those bounds with an elementary proof, and the compression that their noise-stability analysis produces is more aggressive than the one that the norms alone allow.
- [[Information-theoretic generalization bounds]] bound the gap by the mutual information between the sample and the output of the algorithm. A compression bound charges the model for the length of a fixed code, and an information bound charges it for the mutual information between the sample and the output of the algorithm.
- [[Overparameterization]] and [[Double descent]] describe the regime in which the parameter count is larger than the sample size. Compression bounds are not vacuous there because they do not count parameters, and the language-model bound above is computed in exactly that regime.
- [[Implicit bias of gradient descent]] is about which of the many fitting solutions training reaches. A compression bound measures the model that training returns and says nothing about which of the fitting solutions the optimizer selects; [[arora2018stronger]] observe that their bound improves during training and say that making that rigorous is left for future research.
