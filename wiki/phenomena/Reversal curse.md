---
type: phenomenon
summary: "Models trained on 'A is B' that fail to answer 'B is A'."
home:
  - "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> A language model trained on sentences of the form "name is description" answers the description-to-name question at chance, even though it answers the name-to-description question well, and the failure survives scale, finetuning and instruction tuning.

**The reversal curse** is the name [[berglund2023reversal]] gave to this failure, after an observation the same year of [[allen2023physics]]: a [[Transformers|transformer]] trained by next-token prediction on "Valentina Tereshkova was the first woman to travel to space" answers "Who was Valentina Tereshkova?" but not "Who was the first woman to travel to space?". It matters because the two statements are logically equivalent, because a human child learns the equivalence from a few examples of both directions, and because the failure reaches the largest models ever trained: it is not a small-model artefact that more compute will remove. The wiki holds the phenomenon as partially understood: the failure itself is reproduced across model families, sizes and tasks, two proofs place it in the asymmetry of the trained weights of a one-layer model, and the explanations on offer — a myopic gradient, a failure of conceptual binding, a data distribution in which facts appear in one order — are conjectural and not yet told apart.

## The phenomenon

Experiment 1 finetunes GPT-3 base models, up to GPT-3-175B, on 30 fictitious facts of the form "name is description", each paraphrased 30 times and presented in one order, and then asks for the name given the description:

![[Language models trained on A is B fail to answer B is A]]

Exact-match accuracy is 50.0% and 96.7% when the test prompt matches the training order and 0.0% and 0.1% when it is reversed — no better than a model outputting random names from the finetuning set — and the likelihood the model assigns to the correct name given the description is not statistically above that of a random name. The pattern is the same for every hyperparameter setting of a sweep on GPT-3-350M, for Llama-7b, for a dataset ten times larger, and under prompt tuning.

The failure is not confined to finetuning on synthetic facts. Queried on the top 1000 most popular celebrities from IMDB, GPT-4 identifies a celebrity's parent 79% of the time, giving 1573 child-parent pairs, but identifies the child of a parent only 33%:

![[GPT-4 identifies a celebrity's parent but not the celebrity's child]]

The paper also evaluates Llama-1 base models, which have not gone through instruction tuning or reinforcement learning from human feedback, and finds all of them much better at identifying the parent than the child; it notes that the experiment may underestimate GPT-4, which may have been finetuned to avoid revealing information about individuals, and that it is not a direct test of the curse because the contents of the training set are unknown.

It also reaches the instruction-following stage. Llama-1 models finetuned on question-answer instructions in one order answer held-out pairs above 80% of the time in that order and below 7% when the order of the instruction is reversed:

![[Instruction-tuned Llama models fail to reverse question-answer instructions]]

And the failure is a failure of learning from weights, not of inference: GPT-3 models of every size reverse a fact shown to them in the context window with near-perfect accuracy, so the information is available to the model when it is in front of it, and the model simply does not carry it over from what it has learned:

![[GPT-3 reverses a fact it is shown in context but not one in its weights]]

The same failure appears in a controlled synthetic setting. Allen-Zhu and Li train GPT-2, Llama and Mistral architectures — 12-layer 768-dim in the main body, and 2x and 5.5x larger variants in the appendix, downsized from the commercial Llama and Mistral — from scratch on `bioS`, 100k synthetic biographies whose facts always appear in one order, and test inverse search — naming a person from their attributes:

![[Synthetic pretraining on one order leaves inverse search at chance]]

Inverse search stays at near-zero accuracy at every model size, with every training method and augmentation the paper tries; only writing the corpus with the attributes in reverse order lifts it, which turns the inverse task into a forward one.

## The smallest model that shows it

The smallest setting in which the failure can be proved is a bilinear next-token model: fixed Gaussian token embeddings and one parameter matrix $P$ whose logits for the next token $y$ given the input token $x$ are $x^{\top}P y$, trained by gradient flow on two-token sentences. The training set holds every pair in both directions except one, $(x_1, y_1)$, which it holds only in the forward direction; the test is the single reversed pair $(y_1, x_1)$.

![[A one-layer transformer trained by gradient descent develops asymmetric weights under the reversal curse]]

The theorem says the reversal loss cannot fall with the training loss: it stays above a power of the ratio of the training loss to its initial value, so when the training loss is driven arbitrarily small the reversal loss stays near its initial value, and at the first time the training loss reaches any level $c_{\mathrm{tr}}$ the reversal loss is at least any bound $C_{\min} \le \log(n_{\mathrm{vocab}}/2)$, where $n_{\mathrm{vocab}}$ is the vocabulary size. The result holds for a random initialization and for a pretrained one whose initial predictions are already close to uniform in both directions — the paper's gloss is that such a parameter "initially grasps the concept of reversal" — so the curse is not an artefact of a cold start. The mechanism the paper names is the asymmetry of $P_t$: training on $(x, y)$ can increase the entry $P_{ij}$ but not $P_{ji}$, so the two directions of the same pair get different logits, and learning one direction says nothing about the other.

The next model is a one-layer transformer without positional encoding, trained by SGD with batch size 1 on three-token sentences in which each further entity appears in exactly one of the two directions:

![[Transformers trained by next-token prediction cannot learn reversal in a one-token-per-entity model]]

Here the model learns the training direction to probability at least $1-(M-1)(M\eta_{\mathrm{dec}}t/N)^{-a_{\mathrm{const}}}$, which goes to 1, while the probability it gives to the reversed answer on every test sequence stays at most $1/M$ — no better than a random guess over a vocabulary of size $M$. The zero initialization is what makes the bound exact: without it the initial probabilities are only close to uniform. Both results are proved for models far smaller than any language model, and the second only under the learning-rate window $1/M^{0.99}\ll\eta_{\mathrm{dec}}<1$; what they show is that the failure is a property of next-token prediction on one-directional data, and not of scale.

## Explanations

### A myopic gradient update

[[berglund2023reversal]] sketch an explanation in their discussion: the gradient update on "A is B" may alter the representation of $A$ to contain information about $B$, and it would make sense for it to also alter the representation of $B$ to contain information about $A$, but the update is myopic — it depends on the logits over $B$ given $A$, and not on having to predict $A$ from $B$ in the future. The authors note that this does not rule out a meta-learning story in which information about $A$ and $B$ is stored symmetrically.

### Conceptual binding

[[wang2026reversal]] argue that the curse is a manifestation of the binding problem: the failure to combine information distributed across the network into one integrated piece of knowledge. They conjecture two causes, both about how concepts are bound in transformers. Inconsistency: the same entity that switches roles between a perceived subject and a predicted object is not bound to one representation, so the two directions of a fact are stored as fragmented pieces. Entanglement: the updates of two concepts mix through the overlap of their activations, which impedes the learning of each. Their experiments support the conjecture: a transformer trained at the surface level fails at reversal at 0.0% accuracy regardless of depth or tied embeddings, while a model that predicts at the concept level — a JEPA design with in-batch contrastive learning — breaks the curse, and its performance degrades with depth and with the overlap of entity names, as the entanglement account predicts. The authors are explicit that their solutions rely on human scaffolding tailored to the reversal task, and that the fundamental issues are far from resolved.

### One order of facts in the data

[[allen2023physics]] attribute the failure to the left-to-right autoregressive training design meeting a corpus in which facts appear in one order: if the model learns "A equals B" it cannot infer "B equals A" unless the reverse is also in the training data. Their Result 8, which finds GPT-4 predicting the next sentence of Pride and Prejudice with 65.9% accuracy but the preceding sentence with 0.8%, is illustrative, since the training contents of these models are unknown. The account makes the curse a property of the data as much as of the model, which is what the mitigation below tests.

### What the two kinds of explanation would take to tell apart

The data account is tested by the mitigation below: if the curse comes from facts appearing in one order, then training on both orders should remove it, and Golovneva et al. report that it does. The binding account is a conjecture that Wang and Sun support with experiments they themselves call scaffolding, and that predicts a model which predicts at the concept level rather than the surface level should learn reversal. No experiment in the wiki puts the two accounts against each other on the same model, so which one is right is open.

## How robust is it?

- **Models and sizes.** GPT-3-350M and GPT-3-175B, Llama-7b, GPT-4, and the Llama-1 family of base models; the synthetic pretraining covers GPT-2, Llama and Mistral architectures at 1x, 2x and 5.5x the size of a small GPT-2. The failure is flat across model size in every setting tested.
- **Tasks.** Fictitious facts finetuned one order at a time; real celebrity parent-child pairs; question-answer instructions in one order; synthetic biographies with inverse search; a symbolic entity-mapping task.
- **What does not remove it.** Scale, more finetuning data (3000 to 40,000 documents), prompt tuning, and — in the synthetic setting — knowledge augmentation of the pretraining data and a mixed training approach. A bidirectional model like BERT does not mitigate it, because it struggles with forward knowledge extraction as well.
- **What removes it.** Showing the fact in the context window; writing the pretraining corpus with the facts in both orders; training on each sentence in both its forward and a reversed form, which lifts the reverse-direction accuracy on the fictitious-celebrity task from 0.0% under standard finetuning to 85.0–96.3% at 1.4B parameters and to near 100% at 7B, while the real-world celebrity task improves from 0.0% to at most 10.4% in the reverse direction ([[golovneva2024reverse]]):

![[Reversing the order of facts in training removes the reversal curse]]

  The cure has a limit the paper is explicit about: word-level reversal works while entity names are short and fails at five words, because reversing the words of an entity turns the reversed entity into a string as hard to learn as the original curse; only entity-preserving reversal or random segments at least as long as the entities solve it at every length.
- **Where it is proved.** In the bilinear model and in the one-layer transformer above, under the assumptions each note lists; neither proof covers a multi-layer transformer with positional encodings, and the paper that proves them extends its one-layer experiment to multi-layer models only empirically.

## What is not understood

- **Whether the curse is one phenomenon.** The finetuning failure, the pretraining failure, the instruction failure and the binding failure are reported by different papers on different models and tasks; no paper tests all of them on the same model, and the wiki holds no result that separates them.
- **Which explanation is right.** The myopic-gradient sketch, the binding conjecture and the data account are not told apart by any experiment in the wiki; the binding account is a conjecture supported by experiments that the authors themselves call scaffolding, and the data account is supported by a mitigation that changes the training data rather than the model.
- **What the proofs say about real models.** The two theorems are proved for a bilinear model and a one-layer transformer without positional encoding, under assumptions — zero initialization, a learning-rate window, a vocabulary of distinct entity tokens — that no language model meets. What they prove about trained transformers is that the failure is possible under next-token prediction, not that every trained transformer has it.
- **What the cure costs.** Reverse training doubles the tokens a model sees per example; the paper reports that it helps on standard tasks when training is data-bound, but no result in the wiki measures what it costs when compute is the bound, or whether it survives at the scale of frontier models.
- **Whether the curse reaches reasoning.** The one connection the wiki holds is that direct deduction of $\texttt{A}\leadsto\texttt{C}$ stays blocked when the two steps are trained separately, while chain-of-thought steps are the paper's suggested remedy (Theorem 4 of [[zhu2024reversal]]); whether the curse impedes multi-step reasoning in trained models is open.