---
type: concept
summary: The hypothesis that a high-level concept is represented as a direction in a language model's representation space, so that it can be read by a projection and changed by adding the direction.
home:
  - "[[Feature learning]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> The linear representation hypothesis is that a high-level concept—the language a text is in, the gender of a person, whether a tile of a board has been played—is represented as a direction in a language model's representation space, so that the concept can be read by projecting onto the direction and changed by adding it. In the models where it has been tested, the board state of an Othello-playing model is linearly encoded; some features of GPT-2 and [[Mistral 7B]] are not one-dimensional, and lie on circles.

**The linear representation hypothesis** is the claim that concepts are encoded as directions in the activation space of a language model. If it holds, interpreting a model is a matter of finding directions, and controlling it is a matter of adding them: the same vector that says which language a text is in can be used to change the language of the output. The hypothesis has a long history in word embeddings, where differences such as the one from "man" to "woman" were observed to lie in a common subspace ([[park2023linear]], Section 1), and [[engels2024not]] states it in two parts: that all representations in pretrained large language models lie along one-dimensional lines, and that model states are a sparse sum of them (Section 1). [[park2023linear]] give it a formal statement, prove what it implies for probing and steering, and show that the geometry of the representation requires a particular inner product. The evidence for it in trained transformer models is empirical: [[nanda2023emergent]] find a linear representation of the board in an Othello-playing model, and [[engels2024not]] find features that are two-dimensional circles rather than single directions. Whether the hypothesis holds for the concepts of a large language model, and in which form, is not settled by either.

## Intuition

A concept is a factor of variation that can be changed in isolation: the output can change from English to French without changing whether it is about a man or a woman. The hypothesis says that the model stores such a factor as one direction, so that moving along the direction changes the factor and nothing else, and the position along it says how much of the factor is present.

There is a reason to expect the reading half of this from the form of a language model's output. The next-token probability is a softmax of the inner product of a context vector with a token vector, so the log-odds of two tokens is the inner product of the context vector with the difference of the two token vectors. If every pair of tokens that differ only in one concept has the same difference up to a positive scale, then the log-odds for that concept is the projection of the context onto one direction. Reading the concept is then a projection, and writing it is the addition of the corresponding context direction; the two statements below make this precise, and the calculation is the proof of the first of them ([[park2023linear]], Theorem 2.2).

The hypothesis is also natural in the model of [[Superposition]]. If a network stores more features than it has dimensions, the features cannot all be orthogonal, and the natural unit of storage is a direction that is almost orthogonal to the others; that is the model of [[Superposition]], and the interference between the directions is the cost that sparsity buys down. [[nanda2023emergent]] give a second reason: the residual stream of a transformer is a sum of the outputs of its components, so a linear function of it can be decomposed into the contributions of those components, which is what makes a direction traceable to the part of the computation that wrote it.

## The smallest model that shows it

Take a vocabulary of four words—"king", "queen", "roi", "reine"—and two concepts: male to female, and English to French. Put the representation space in dimension $D = 2$ and give the four words the unembedding vectors

$$g(\text{king}) = (1, 0), \quad g(\text{queen}) = (0, 1), \quad g(\text{roi}) = (2, 1), \quad g(\text{reine}) = (1, 2).$$

The four vectors form a parallelogram: "roi" is "king" shifted by $(1,1)$, and "reine" is "queen" shifted by the same vector. The differences that change only the gender are

$$g(\text{queen}) - g(\text{king}) = (-1, 1), \qquad g(\text{reine}) - g(\text{roi}) = (-1, 1),$$

so both pairs point along the same direction, which is the unembedding concept direction of male to female. The differences that change only the language are $g(\text{roi}) - g(\text{king}) = (1,1)$ and $g(\text{reine}) - g(\text{queen}) = (1,1)$, which is the direction of English to French. The two directions are orthogonal in the Euclidean inner product, so in this construction the Euclidean inner product is a [[causal inner product]].

Now take a context $x$ whose embedding is $e(x) = (e_1, e_2)$. The log-odds that the output is "queen" rather than "king", conditioned on its being one of the two, is $e(x)^\top(-1,1) = e_2 - e_1$; for "reine" rather than "roi" it is the same $e_2 - e_1$. So one number, the projection of the context onto $(-1,1)$, says how strongly the context favours the female member of either pair. Adding the context direction of male to female to $e(x)$ shifts that number and, because the language direction is orthogonal to it, leaves the log-odds of the language unchanged. That is the content of the two theorems below, in the smallest case.

This is a construction, not a trained model: it shows what the hypothesis asserts and how the algebra works. Whether training produces such vectors is a question about a particular model, and the evidence for it is empirical.

## Formal statement

The formalization needs a notion of a concept and of the model that represents it. [[park2023linear]] define a concept as a latent variable that is caused by the context and causes the output, with an order between the two values that makes a direction's sign meaningful.

![[Concept variable]]

[[park2023linear]] formalize a language model by the form of its output distribution: an embedding of the context, an unembedding of each token, and a softmax over their inner products.

![[Softmax language model]]

A concept is represented in the token space if all its counterfactual differences lie along one direction, and in the context space if all the context differences that move it and nothing else do.

![[Unembedding concept direction]]

![[Embedding concept direction]]

The first theorem ([[park2023linear]], Theorem 2.2) connects the token-space direction to the measurement notion of a linear representation: it is the direction of a logistic regression that predicts the concept from the context.

![[A concept direction acts as a linear probe]]

The second ([[park2023linear]], Theorem 2.5) connects the context-space direction to the intervention notion: adding it changes the target concept and no concept that is causally separable from it.

![[Adding a concept direction changes that concept only]]

Together the two say that the unembedding direction is the direction of a probe and the embedding direction is a steering vector. The causal inner product of Section 3 is what identifies the two directions, so that a subspace, a probe and a steering vector are one notion ([[park2023linear]], Theorem 3.2). The theorems are about any model whose next-token distribution has the softmax form; they do not say that a trained model has such directions, and nothing in them depends on the data, the training objective, the optimizer or the size of the model.

## Evidence and limits

The theorems are conditional. The evidence that trained models have such directions is empirical, and comes from a small model inspected directly and from features found by sparse autoencoders in larger ones.

The first piece of evidence is an Othello-playing transformer, whose board state is linearly encoded relative to the player whose turn it is, and whose predictions change when the probe directions are added to the residual stream.

![[The board state of OthelloGPT is linearly encoded relative to the player]]

This is one model on one task, and the task is a board game, not language modelling. The source reports the accuracy of a probe and the effect of an intervention; it does not prove that the model's computation is linear, and it says that probing is correlational rather than causal, that the interventions are its evidence, and that why a linear representation emerges is left to future work ([[nanda2023emergent]], Sections 4.1 and 6.2). The probe is fitted to the representation it reads, so its accuracy shows that the information is linearly decodable; the intervention is what shows that the model uses the direction.

The second piece of evidence points the other way, and limits the strong form of the hypothesis. The strong form says that every feature is a one-dimensional direction, so that a model's state is a sparse sum of directions. The features that [[engels2024not]] finds contradict the first of these claims.

![[GPT-2 represents days, months and years on circles]]

In GPT-2, the days of the week, the months of the year and the years of the twentieth century are arranged on circles, which are two-dimensional: a point on a circle needs two coordinates, and no rotation and translation makes the distribution a product of independent one-dimensional parts or a mixture with a lower-dimensional part.

![[Mistral 7B represents days and months on circles]]

In Mistral 7B, the days and the months are on circles too, and the paper reports that intervening on the circular subspace changes the model's answer to calendar questions. The paper calls these features linear in the sense that they lie in a low-dimensional linear subspace, and non-linear only in the sense that the subspace is not one-dimensional. What they contradict is the claim that every feature is a single direction, not the claim that features are subspaces ([[engels2024not]], Section 1).

The hypothesis also has an older body of evidence in word embeddings, where analogies such as "king" is to "queen" as "man" is to "woman" were read as a common direction. [[park2023linear]] describe that literature as the origin of the subspace notion, and its main experiments are on LLaMA-2 7B, with 22 concepts from the BATS analogy set, four language pairs and a frequency concept (Section 4); Appendix D.2 repeats the inner-product comparison on Gemma-2B.

A further limit is that the geometry is not given by the model. The softmax distribution is unchanged by an invertible linear transformation of the representation, so the model does not single out an inner product, and a cosine similarity computed with the Euclidean inner product need not respect the concepts. [[park2023linear]] show that a causal inner product, under which causally separable concepts are orthogonal, is characterized by the covariance of the unembedding vectors under an assumption about words sampled uniformly from the vocabulary, and that it is unique only up to a diagonal matrix, which they fix to the identity without a principle for the choice.

## Relation to other ideas

The hypothesis is the assumption behind the model of [[Superposition]]: a network stores more features than it has dimensions when each feature is a direction, and the interference between non-orthogonal directions is the cost that sparsity buys down. The multi-dimensional features of [[engels2024not]] generalize that picture from directions to subspaces: the unit of storage is a low-dimensional subspace, and the superposition hypothesis becomes a statement about almost-orthogonal subspaces rather than almost-orthogonal vectors.

The causal inner product is what makes the two spaces of a language model comparable, and it is the reason the paper can turn a direction found in the unembedding space into a steering vector in the context space ([[park2023linear]], Theorem 3.2).

![[Causal inner product]]

![[A causal inner product unifies the two concept directions]]

This also bears on how a cosine similarity or a projection onto a direction should be read: it is meaningful for the causal inner product, and not for an arbitrary one. The paper's experiments use the inner product estimated from the covariance of the unembedding vectors, which is the choice of Equation 3.3 ([[park2023linear]], Theorem 3.4).

What is open is how far the hypothesis reaches. The evidence for one-dimensional directions on this page is a linear probe on one small Othello model, the concepts that [[park2023linear]] read as directions in LLaMA-2 7B, and the word-embedding literature; the evidence against the strong form is a small number of circular features in two models. Whether the features of large language models are mostly one-dimensional, mostly subspaces of a few dimensions, or a mixture, and whether the directions that probing finds are the ones the model uses, are questions that neither source settles for models at large ([[nanda2023emergent]]; [[engels2024not]]).
