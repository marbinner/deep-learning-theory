---
type: concept
summary: How the attention weights of a transformer move from uniform to concentrated on a few context tokens during training, how several heads come to differ, and what the theory and the measurements say about it.
home: "[[Architectures]]"
prerequisites: ["[[Attention mechanism]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> In the one-layer transformer whose training dynamics are analysed, self-attention moves from uniform to concentrated on the context tokens that are distinct for the next token; in a vision transformer the same concentration can go too far: the attention entropy collapses, and the source reports that this collapse and training instability appear together, while saying that a causal relation between them is unclear. For simplified attention layers on random data of large dimension, whole training paths have exact descriptions: a few numbers suffice when each head reads a few directions, and infinitely many are needed in general when an attention matrix of large rank is trained through its query and key factors. For two structured tasks, finding a hidden tree of dependencies between positions and searching a graph depth first, it is proved that reduced attention models reach a small loss, from a chosen start and with exact gradients.

Attention is the only place where a transformer mixes information between positions, so what its weights do decides what the model can use. At initialization the weights of a head are close to uniform over the context, as they are in the random-embedding models of [[bietti2023birth]] and in the zero-logit analysis of [[tian2023scan]], and a uniform mixture treats an informative token and a filler alike. During training the weights of a trained model become far from uniform: a few positions receive most of the mass of each query, which is what [[tian2023scan]] reports on text and [[zhai2023stabilizing]] reports on images. This page is about that movement — which tokens gain the weight, how the gain stops, what goes wrong when it does not stop, and how long it takes in the models that can be solved. The concentration is measured by the [[attention entropy]] of the head, the entropy of its [[attention map]]; the theory is developed for a one-layer model, and the measurements are on transformers trained on text and on images.

## Intuition

A softmax over positions makes the attention weights compete: the weight of one position can rise only if the weights of the others fall. What decides the winner is the gradient of the loss with respect to the logits, and in next-token prediction that gradient rewards a position when attending to it improves the prediction of the next token. A token that occurs in the contexts of many different next tokens does not discriminate between them: raising its weight helps in every class and therefore does not separate the classes, while the normalisation takes the gain back from the positions that do discriminate. A token that occurs with one next token only does the opposite, and its weight grows. This is the intuition behind the frequency and discriminative biases that [[tian2023scan]] derive for a one-layer transformer: the mass moves to the distinct tokens and away from the common ones.

The same competition explains why the movement stops. The attention logits of the winning token grow and the softmax sharpens, and the growth then passes a phase transition, after which the attention changes only logarithmically (Theorem 4). [[tian2023scan]] describes the resulting run as a scan followed by a snap: at first the ranking of tokens is rearranged gradually, and then, at a time it relates to the two learning rates, the pattern changes only logarithmically and the token combination is effectively fixed.

Concentration is not always a sign of a good solution. When the logits grow faster than the rest of training can follow, the attention entropy can fall to near zero, and [[zhai2023stabilizing]] finds that this collapse accompanies unstable training. A head that attends to a single position for every query has stopped selecting, and [[zhai2023stabilizing]] notes that the resulting failure tends to come with large gradient norms rather than with vanishing gradients.

## The smallest model that shows it

The smallest model in which the movement can be followed exactly is the one-layer transformer of [[tian2023scan]]. It has one softmax self-attention layer and one decoder layer, no positional encoding, and a sequence long enough that the frequency of a context token in a sequence is its conditional probability. The data are the [[sequence-class data model]]: every sequence belongs to one class, fixed by its next token, the context tokens of a class are drawn from a distribution over the vocabulary, and the context tokens that occur with one class only are called distinct while those that occur with several are called common. The analysis reparameterizes the model by two token-pair matrices of logits, one for the attention layer and one for the decoder, and follows their gradient dynamics at batch size one. The decoder is assumed to learn much faster than the attention layer, which lets the source first derive the decoder's gradient dynamics and then feed that gradient into the attention logits.

In that model the prediction at the last position depends on the context through the attention weights alone, since there is no positional encoding and no feed-forward layer. Whether the weight of a context token rises or falls is therefore a statement about what the model will use, and [[tian2023scan]] reads it from the sign of the derivative of one logit.

## Formal statement

The first exact statement, Theorem 2 of [[tian2023scan]], says which tokens win the competition. It is proved for the one-layer model, and it separates the fates of the two kinds of context token: the distinct tokens gain attention logit and the common tokens lose it.

![[Distinct context tokens gain attention and common tokens lose it]]

The theorem does not say why the entropy should be able to fall so far; for that, the second result, Theorem 3.1 of [[zhai2023stabilizing]], bounds the entropy from below for any softmax attention layer of fixed weights and inputs. It shows that the smallest entropy a layer can have falls exponentially fast as the product of the spectral norm of its key-query product and the spectral norm of its input Gram matrix grows, so a layer whose logits grow large can concentrate without any further change to the data.

![[Attention entropy is bounded below by the query-key spectral norm]]

The theorem of [[tian2023scan]] says which positions receive the mass in the analysed model, and the theorem of [[zhai2023stabilizing]] says how little entropy is available once the logits are large, in any attention layer. Neither says that the spectral norm does grow during training; the first says that the attention logits of distinct tokens grow in its setting, and the second converts logit magnitude into a floor on the entropy.

### Exact descriptions in high dimension

The theorems above give signs and bounds. In a second line of work the tokens are Gaussian vectors and their dimension tends to infinity. Then the randomness of single training steps averages out, and training follows a deterministic path. How many numbers describe this path depends on the form of the attention.

When each head has one attention vector that does not depend on the sequence, and the signal lies along a few fixed directions, the overlaps of the heads with these directions suffice.

![[SGD on averaged attention heads follows a closed gradient flow of their overlaps]]

In this model all heads first move together. They [[Attention heads separate after a time of order log d|separate after a time that grows like the logarithm of the dimension]], by an argument that is partly heuristic, and then [[Attention heads learn the hidden directions one after another in order of variance|learn the directions one after another]]. What decides whether heads come to differ in general is the open problem [[Specialization of attention heads]].

When the attention matrix has a rank that grows with the dimension, the loss still depends on finitely many averages of the matrix. But if the matrix is trained as a product of a query and a key factor, its training does not reduce to finitely many numbers.

![[SGD on a tied attention matrix follows an infinite hierarchy of spectral moments]]

The system can be cut after finitely many moments with [[Truncating the moment hierarchy of tied attention has an exponentially small error|an error that shrinks geometrically]] when the weight decay is large. In a solvable example [[No fixed finite system of equations reproduces the training of a tied attention matrix|no fixed finite system is exact for every start]]. The equations also say how long it takes to find a teacher from a start that carries no information on it. If query and key matrix are tied, [[Tied attention finds its teacher after order d squared log d samples|order $d^2\log d$ fresh samples]] are enough, under a mild condition on the loss. If they are separate, [[Untied attention finds its teacher early only if the fast shift of its means breaks the symmetry|this holds only when a fast first phase has broken a symmetry]].

If the attention matrix is trained without factors, finitely many numbers suffice, but training [[An attention matrix trained directly can stay uninformed about its teacher for order d squared log d samples|can stay uninformed]] on this scale. So the way an attention matrix is written as a product changes what training finds.

All these theorems cover a fixed interval of rescaled time as the dimension grows. They do not describe what happens after times that grow with the dimension in that unit.

### Sets that training does not leave

A third kind of theorem holds for all of training but says less about the path. If the data do not change when tokens are relabelled, the expected gradient does not change either, and it keeps the weights in a set of low dimension.

![[Exact gradient descent keeps a transformer in the invariant manifold of inductive reasoning]]

Each direction of this [[Invariant manifold of inductive reasoning|set]] is one step that a head can perform, such as attending to the previous token or to an earlier copy of a token. The theorem needs a start inside the set and the exact gradient. Whether training from random weights is drawn to it is [[A small transformer trained by SGD lines up with the invariant manifold and grows four of its directions|seen in one small network]] and not proved. A related theorem [[Population gradient descent from zero confines an in-context lookup transformer to nineteen parameters|for weights that start at zero]] leaves 19 parameters. After a further reduction to three, it leads to [[The formation time of an induction head grows as the square of the number of context pairs|the order of the time]] at which an induction head forms.

The same argument works for a model that learns to search a graph. There [[The relabelling-symmetric weights of the search layer are invariant under gradient flow|the weights that treat all vertices of the graph alike]] form an invariant set with eight dimensions. In simulations with sampled gradients the weights [[Training on sampled relabellings leaves the symmetric weights of the search layer and comes back|leave this set early and come back to it later]]. All these runs start inside the set. So they show that the symmetric form survives noise in this model, and not that training from random weights finds it.

### Learning a structured task from start to finish

The theorems so far describe a path, or a set that contains it. Two theorems go further for reduced models and show that training ends with a solution of the task.

In the first task every token depends on one earlier token, its parent. Which position is the parent of which is the same in all sequences, and the model has to find it out. If the parent is always the previous token, this is the task of an induction head.

![[Layerwise training writes a latent causal tree into the first attention layer]]

Why does the first layer find the parents? [[The gradient of the first attention layer is largest at the parent of a token|Its gradient gives every earlier position a score]], and at the parent this score is the statistical dependence between the two tokens. Dependence can only get weaker along a chain, so no other earlier position beats the parent. This is the step in which the data decide where the attention goes.

In the second task the model continues a depth-first search on a graph. One head has to vote for the children that have not been visited, the other for the way back, and the first has to win whenever both have something to say.

![[Two attention heads trained on one relabelled search learn depth-first search on every graph of that size]]

The two theorems, and the earlier ones on this page, differ in what they train and for how long.

| Result | What is trained | Start | Gradient | Time covered |
|---|---|---|---|---|
| [[Layerwise training writes a latent causal tree into the first attention layer]] | two matrices, one after the other | one fixed point: zero, and a small multiple of the identity | exact | up to a chosen last step in each stage |
| [[Two attention heads trained on one relabelled search learn depth-first search on every graph of that size]] | four matrices of one layer, together | small weights inside a symmetric set | exact | all late times |
| [[The formation time of an induction head grows as the square of the number of context pairs]] | three numbers, together | zero | exact | until the head has formed |
| [[Exact gradient descent keeps a transformer in the invariant manifold of inductive reasoning]] | all attention matrices and the output map, together | inside the invariant set | exact | all steps, but no path and no end point |
| [[SGD on averaged attention heads follows a closed gradient flow of their overlaps]] | all heads of one layer, together | random | a fresh batch at each step | a fixed interval of rescaled time |

No row has it all: random starting weights, sampled gradients, layers that are trained together and an end point that solves the task. In experiments on the first task, all weights are trained together from zero on batches, and the first layer again attends to the parents (Section 3.1 and Appendix C of [[nichani2024transformers]]). This is not proved.

## Evidence and limits

The theory of concentration is for one layer, one head and a sequence with no positional encoding, as [[tian2023scan]] states it. The evidence that the movement also happens in trained models is of two kinds.

The first is what happens to the lowest attention layer of transformers trained on text. [[tian2023scan]] trains a one-layer and a three-layer transformer on WikiText and reports that the first-layer attention becomes sparse during training and then freezes, even though the learning rate does not change.

![[The first attention layer of a transformer trained on text becomes sparse]]

The second is the two-layer model of [[bietti2023birth]], which is closer to a standard transformer than the one-layer analysis: its embeddings and most of its value and output matrices are frozen at random, and the task is a bigram model in which some transitions are sequence-specific. There the order of learning is top-down. The output matrix learns the output associations while attention is still near-uniform, and only then do the key-query matrices learn to focus attention on the relevant tokens.

![[Key-query matrices learn to focus attention after the output matrix]]

The measurements also show the failure mode. In a vision transformer on ImageNet-1k, [[zhai2023stabilizing]] reports that doubling the learning rate collapses the attention entropy to near zero and the training diverges.

![[Doubling the learning rate collapses attention entropy in a vision transformer]]

Five limits follow from these sources.

- **The exact descriptions are for reduced models.** The closed equations of [[sagitova2026specialization]] have one layer without value matrices, and those of [[xu2026highdimensional]] follow query-key matrices only. The invariant set of [[musat2026invariant]] is proved for fixed value maps and one trained matrix in place of queries and keys. The model of [[nichani2024transformers]] has two trained blocks, and that of [[ma2026transformers]] one trained layer without a softmax. None of them covers a full transformer with feed-forward layers trained by Adam.
- **The start and the order are chosen, not found.** In both theorems on structured tasks the start already points towards the solution: a multiple of the identity prefers equal tokens. Layerwise training also fixes which layer learns first. In the two-layer model of [[bietti2023birth]] above, where nothing fixes it, the output matrix learns before the attention does.
- **The theorems on concentration are for the one-layer model.** The sign results of [[tian2023scan]] are derived for one head, no positional encoding and a long sequence, and its experiments depart from them: they train with minibatches, using the reparameterized logits on the synthetic data and the standard parameterization on WikiText. The paper states its phase-transition result under a further approximation with a single common token and a single shared query token.
- **Which tokens win is not measured in the larger models.** The observation on WikiText says that the first-layer attention becomes sparse and freezes; it does not identify the positions that the weight lands on. The one-layer theorem identifies them only in its own data model, and the two-layer model of [[bietti2023birth]] identifies them through a probe of the stored associations rather than through the entropy.
- **Entropy collapse is a correlation.** The vision-transformer measurement shows that low attention entropy and instability appear together, with a temperature intervention that makes one happen on purpose; the source does not prove that the low entropy causes the instability, only that the two accompany each other across the settings it tries. The source also distinguishes entropy collapse from the rank collapse of [[Rank collapse in transformers]], a different failure in which the attention output loses rank.

## Relation to other ideas

The movement is the training-side counterpart of what a trained attention layer computes. The [[Attention mechanism]] can be read as a kernel smoother, as retrieval from an associative memory, or as a routing of information; the theorems here describe how training arrives at one of those readings, by making the weights of a few keys large. The associative-memory view is the one [[bietti2023birth]] uses: the weight matrices store outer products of embeddings, and the attention map selects which stored pair is read.

The end point of the movement is the circuit that [[Induction heads|induction heads]] describe. In the two-layer model of [[bietti2023birth]] the previous-token head and the induction head are the two attention layers, and the top-down order in which they learn is the order in which the training dynamics supplies the associations the other layer needs.

The entropy is the quantity that ties the theory to the measurement, but it is a coarse summary: it says how spread the attention is, not whether it lands on the token that matters. That is the open question this page poses: the one-layer theorem of [[tian2023scan]] names the tokens, the measurements of larger models in [[tian2023scan]] and [[zhai2023stabilizing]] give the sparsity and the instability, and neither source states which tokens receive the weight in the larger trained models.