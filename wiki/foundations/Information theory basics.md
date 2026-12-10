---
type: foundation
summary: "Entropy, mutual information and Kullback-Leibler divergence: what they measure, the inequalities that relate them, and where the wiki uses them."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> The Kullback–Leibler divergence is the expected logarithmic ratio of two distributions; the entropy is the expected negative log-probability of a draw; and the mutual information between two variables is the divergence of the product of their marginals from their joint distribution, which is also the reduction in uncertainty about one when the other is known. The divergence is never negative, and processing a variable can only reduce the information it carries.

**Information theory** quantifies uncertainty and dependence with a small family of quantities built from one another. This page follows the introduction of [[chodrow2017divergence]], which takes the Kullback–Leibler divergence as the basic object and derives the Shannon entropy from it: the entropy is the logarithm of the alphabet size less the divergence of the uniform distribution from the distribution. It defines the mutual information as the entropy of one variable less its conditional entropy given the other, and then proves that this equals the divergence between the joint distribution and the product of the marginals. The three quantities are the vocabulary in which the wiki states its information-theoretic generalization bounds: the mutual information between a sample and the hypothesis an algorithm returns is the quantity that [[Information-theoretic generalization bounds]] bounds the generalization gap by, and the Kullback–Leibler divergence is the divergence from a prior that [[PAC-Bayes bounds]] measures.

The page treats discrete random variables on finite sets, as [[chodrow2017divergence]] does. The source explains why it does not define the differential entropy of continuous variables: that quantity can be negative and is not invariant under a change of coordinates, so it does not serve as a measure of uncertainty (its Section 2). The same restriction is kept here.

## Definition

The basic object is the divergence of one distribution from another. It is the expected logarithm of the ratio of the two probabilities, and it is infinite when the second distribution gives zero probability to a value that the first gives positive probability.

![[Kullback-Leibler divergence]]

The entropy is the logarithm of the size of the finite set less the divergence of the uniform distribution from the distribution. It measures how many nats a draw from the distribution costs on average, and it is largest for the uniform distribution.

![[Entropy of a random variable]]

Conditioning reduces the uncertainty, and the conditional entropy is the entropy of the pair less the entropy of the conditioning variable. The source states this relation as its Theorem 5.

![[Conditional entropy]]

The mutual information is the amount by which knowing one variable reduces the entropy of another, and it is also the divergence between the joint distribution and the product of the marginals. The two forms are equal by the source's Theorem 7.

![[Mutual information]]

The same construction applies when a third variable is known. The conditional mutual information averages the mutual information in the conditional distribution over the values of the third variable.

![[Conditional mutual information]]

## A worked example

The source's running example is a card drawn from an infinite deck. Let $U$ be the suit and $V$ the color. The four suits are equally likely, so

$$\mathrm{H}(U) = \log 4 = 2 \log 2 .$$

Given the color, two suits remain, so

$$\mathrm{H}(U \mid V) = \log 2 .$$

The mutual information is the difference,

$$\mathrm{I}(U;V) = \mathrm{H}(U) - \mathrm{H}(U \mid V) = 2 \log 2 - \log 2 = \log 2 ,$$

so the color halves the uncertainty about the suit. The source computes the same three numbers (its Sections 4 to 6) and uses them to explain the Bayesian reading of the entropy: the entropy is the expected log-loss of the best predictor of a draw, and the mutual information is the value of being told the color before guessing.

## Facts used in this wiki

The first fact is that the divergence is never negative. It is what makes the entropy at most the logarithm of the alphabet size, and the mutual information nonnegative.

![[Gibbs' inequality]]

The entropy is largest exactly for the uniform distribution. The bound is what makes a choice among finitely many equally likely values cost the logarithm of their number.

![[Entropy is at most the logarithm of the alphabet size]]

The mutual information is nonnegative, and it is zero exactly for independent variables. This is the sense in which it measures dependence: it is zero for independent variables and positive otherwise.

![[Mutual information is nonnegative and vanishes only for independent variables]]

The chain rule splits the information that a pair carries about a third variable into the information in one member of the pair and the information in the other given the first. It is the step that turns a bound in terms of the information of the whole sample into a bound in terms of the information of each example.

![[Chain rule for mutual information]]

The data processing inequality says that processing cannot create information: if one variable is a function of another, the information the processed variable carries about a third can only fall. Pre-processing the sample and post-processing the hypothesis are therefore operations that cannot increase the input-output information of an algorithm.

![[Data processing inequality]]

## Where it is used

- [[Information-theoretic generalization bounds]] bounds the expected [[generalization gap (definition)|generalization gap]] of a learning algorithm by the [[input-output mutual information]] between its training sample and the hypothesis it returns. The chain rule is used in the proof of the individual-sample bound, and the data processing inequality in the argument that pre-processing the sample and post-processing the hypothesis cannot increase the information.
- [[PAC-Bayes bounds]] bounds the test error of a randomized predictor by its expected training error plus a term in the Kullback–Leibler divergence of the distribution over hypotheses from a prior fixed before the data.
- [[Cross-entropy loss]] is the negative logarithm of the probability that a model gives to the label. The entropy is the smallest expected value of that loss over predictive distributions, attained when the predictive distribution is the true one, which is the source's Bayesian characterization of the entropy (its Definition 6 and Theorem 4).
