---
type: concept
summary: "In-context prediction as implicit posterior inference over the tasks seen in pretraining."
home: "[[Scale and emergence]]"
prerequisites: ["[[In-context learning]]", "[[In-context learning (definition)]]"]
frameworks: ["[[Bayesian deep learning]]"]
models: []
explains: ["[[In-context learning]]"]
status: partial
review: draft
---

> [!claim]
> A language model that has been pretrained on a mixture of latent concepts predicts by inferring, from the examples in its prompt, which concept generated them, and completing the query as that concept would; in-context learning is then Bayesian inference over the concept, performed implicitly by the model's next-token distribution.

**In-context learning as Bayesian inference** is the account of [[In-context learning]] that [[xie2022explanation]] give. Pretraining is modelled as a mixture over *latent concepts*, each a hidden Markov model over tokens, and a prompt is a run of examples that all come from one concept. A model that fits the pretraining distribution then predicts the query by marginalizing over the concepts: it forms a posterior over which concept the prompt came from and predicts as the most likely concept would. The account matters because it turns a question about the weights of a trained network into a question about one conditional distribution — that of completions given prompts under the pretraining distribution — and because it isolates exactly when the implicit inference succeeds.

## Intuition

> [!intuition] Why a prompt is evidence about a concept
> The examples in a prompt are not independent draws from the pretraining distribution: they are concatenated, and the transitions between them are unnatural. What they have in common is the concept that generated each of them. Read together, the tokens of the examples are evidence about that concept, and the more examples there are, the stronger the evidence.

The account rests on one observation about what a pretrained model computes. [[xie2022explanation]] assume the model fits the pretraining distribution exactly, so that the question of in-context learning becomes the question of the conditional distribution of completions given prompts under that distribution. A prompt is generated from a different distribution than the pretraining distribution — its examples are concatenated from one concept, which makes the prompt a low-probability sequence under the pretraining distribution — so the conditional distribution is not the one Bayes' rule would give for independent, on-distribution data. The model nonetheless predicts by

$$p(\text{output} \mid \text{prompt}) = \int p(\text{output} \mid \text{concept}, \text{prompt}) \, p(\text{concept} \mid \text{prompt}) \, \mathrm{d}(\text{concept}),$$

the *posterior predictive distribution*: it averages the completion under each concept, weighted by the posterior probability of that concept given the prompt. If the posterior concentrates on the prompt concept as the examples accumulate, the model learns by marginalization, "selecting" the prompt concept, and in-context learning is Bayesian inference performed implicitly. The canonical tool for such concentration, the Bernstein–von Mises theorem, does not apply here, because the prompt examples are not independent under the pretraining distribution and are not drawn from it; the analysis has to overcome the mismatch between the two distributions rather than assume it away.

> [!example] Names and nationalities
> Suppose the pretraining documents are wiki biographies that move from a name to a nationality to an occupation. A prompt instead alternates name, nationality, name, nationality, from one hidden concept. The transition from "German" to "Mahatma Gandhi" is a low-probability transition under the pretraining distribution, and the prompt formatting — the delimiter between examples — is another source of mismatch. The model still infers the concept, because the tokens within each example carry signal about it that outweighs the cost of the unnatural transitions between them.

## The smallest model that shows it

The smallest model that shows the effect is the one the account is built on: a pretraining distribution that is a mixture of hidden Markov model concepts, and a prompt that is a concatenation of examples from one of them.

Each pretraining document is a length-$T$ sequence of tokens generated from the mixture

$$p(o_1, \dots, o_T) = \int_{c \in \mathcal{C}} p(o_1, \dots, o_T \mid c) \, p(c) \, \mathrm{d}c,$$

where a latent concept $c$ is drawn from a prior $p(c)$ over a family $\mathcal{C}$ of concepts and then generates the document through a hidden Markov model: the concept determines the transition matrix of the model's hidden states. A prompt is a concatenation of $n$ training examples and one test input, all conditioned on a shared prompt concept $c^\star$, with a special delimiter token between consecutive examples; the test input is sampled like the inputs of the examples, but its output is not shown. The goal is to predict the test output by predicting the next token.

Two facts make the account work. First, the latent variable is what the prompt reveals: the examples are independent given the prompt concept, and the analysis tracks a second latent object as well, the start hidden state of the test input, whose posterior the predictor's argmax depends on. Second, the transitions between examples can be unnatural, so the prompt is a low-probability sequence under the pretraining distribution, and the analysis has to show that the within-example signal still identifies the concept. The hidden Markov structure is what makes the within-example signal computable: each token's distribution is determined by the concept's transition matrix, so the tokens of an example are evidence about that matrix.

The account is tested on a synthetic dataset built from this model, the Generative IN-Context learning dataset (GINC): a uniform mixture of five hidden Markov model concepts, with about ten million tokens, from which transformers and LSTMs are pretrained.

## Formal statement

The account is one theorem and one empirical finding. The theorem is the precise statement of when the implicit inference succeeds.

![[In-context learning is implicit Bayesian inference over latent concepts]]

The theorem says that under a *distinguishability* condition — for every concept other than the prompt concept, the Kullback–Leibler divergence that the tokens of an example give about the prompt concept outweigh the error from the mismatch between the prompt and pretraining distributions — the in-context predictor converges to the predictor that knows the prompt concept, and attains the optimal 0-1 risk as the number of examples grows. The condition is a signal-to-error ratio: the left-hand side is what the examples say about the concept, the right-hand side what the mismatch costs. When it fails, because some concept is close to the prompt concept in output distribution, the source bounds the excess 0-1 risk instead: it decreases as the length of each example grows, roughly as the inverse of that length, so that information in the inputs, not only in the input-output mapping, contributes to in-context learning.

The empirical finding is that the account holds on data built from the model.

![[In-context learning emerges from pretraining on a mixture of latent concepts]]

Transformers and LSTMs pretrained on GINC learn in context, and the learning improves with the number of examples and with the length of each example, as the theory predicts. The ablations locate the source of the effect: pretraining on a single concept, or on data with random transitions that contain every token transition but no concepts, or prompting with concepts outside the pretraining family, each removes in-context learning. The latent concept structure of the pretraining distribution is what the account says it is.

## Evidence and limits

The evidence is the GINC experiment and its ablations, reported above. The limits are the ones the source states.

- **The theory analyses a distribution, not a trained network.** It assumes the model fits the pretraining distribution exactly, with enough data and expressivity. The simulations train models that *approximate* the distribution, and the source reads their success as evidence that the properties of the distribution transfer to the model, but the theorem is a statement about the conditional distribution of a model that fits the distribution, not about the weights of a trained transformer.
- **The data is small and synthetic.** GINC has five concepts and about ten million tokens. The source leaves the effect of model scaling and model architecture open, and says its experiments bring up open questions beyond its theory, which only studies the pretraining distribution; it can study in-context learning, a large-scale phenomenon, at this small scale because the complexity of the pretraining distribution is small.
- **The prompt distribution is not the pretraining distribution, and the theory does not remove the mismatch.** It shows that the within-example signal can outweigh the mismatch under distinguishability, and bounds the error when it cannot; it does not produce a prompt distribution that matches the pretraining distribution.
- **The examples are dependent under the pretraining distribution.** The Bernstein–von Mises theorem, which would give posterior concentration for independent on-distribution data, does not apply; the analysis handles the dependence through the delimiter structure, with a constant error per example.

> [!open]
> Whether the account extends to real pretraining data, to concepts outside the pretraining family, and to the dependence of in-context learning on model scale and architecture is left open by [[xie2022explanation]]. The source also leaves to future work the extension of the analysis to examples of variable length, and the bridging of the mismatch between training examples of fixed length and test examples of random length.

## Relation to other ideas

The source contrasts the account with topic models such as latent Dirichlet allocation, which also have document-level latent variables but learn them with an explicit algorithm — expectation-maximization, variational inference or MCMC; here, learning is a natural result of Bayesian inference without an explicit inference algorithm. It also contrasts it with meta-learning: meta-learning models are trained to learn, while in-context learning emerges from pretraining.

The account connects to [[Bayesian deep learning]] in that it reads a trained model's prediction as posterior inference over a latent variable, but it differs in that the inference is implicit: there is no explicit inference algorithm, no expectation-maximization or variational step. The latent variable is inferred by the model's next-token distribution alone.
