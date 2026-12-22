---
type: open-problem
summary: "When do initially similar heads learn complementary roles, and when do they keep making redundant predictions?"
home: "[[Open problems]]"
prerequisites: ["[[Multi-head attention]]", "[[Training dynamics of attention]]"]
status: open
review: draft
---

> [!open]
> For a transformer layer whose attention heads start as independent draws from one distribution, which properties of the data, of the architecture and of the training rule decide whether the heads come to do different things, at what time in training this happens, and whether the heads that remain copies of others are harmless?

## The question

The heads of a [[Multi-head attention|multi-head attention]] layer have the same form, and exchanging two of them does not change the function of the layer. At the start of training they differ only by the random draw of their weights. After training some heads have a recognizable role, such as the [[Previous token head|previous-token head]] and the [[Induction head|induction head]], and others seem to repeat what another head does. Specialization is the passage from the first state to the second.

No paper states the question for general transformers in a form that could be proved or refuted. One paper states a precise part of it, as a conjecture about one attention layer whose heads are averaged. Its [[Specialization time of attention heads|specialization time]] is the first time at which two heads differ by a fixed amount in what they attend to.

![[Conjecture that the rescaled specialization time of attention heads is deterministic]]

A precise general statement lacks two definitions.

- **A role.** In the model of the conjecture the role of a head is its overlap with directions that are planted in the data. In a language model roles are found afterwards, by reading attention patterns or by removing heads. No definition covers both.
- **Redundancy.** Two heads can attend to different tokens and still be redundant for the loss. They can also look alike and both be needed. The definition should be about what happens when a head is removed, not only about its weights.

## What is known

**One layer, averaged heads, planted directions.** The most complete account in the sources of this page is for the task of [[Token extraction with hidden sequence-dependent directions|extracting the one token that carries a signal]]. The layer has no value matrices, and its heads vote with equal weight. For a large token dimension the training of all heads [[SGD on averaged attention heads follows a closed gradient flow of their overlaps|reduces to a fixed number of equations]]. This is proved, for times that do not grow with the dimension. From these equations the source derives two phases, with an argument that is only partly rigorous.

![[Attention heads separate after a time of order log d]]

The reason for the delay is symmetry. If all heads are the same, their gradients are the same, so the set of identical heads is invariant under the flow. Measured by their overlaps with the planted directions, the heads start very close to this set, at a distance that shrinks as the dimension grows. They first move along it together. Then the small differences grow exponentially, and the heads leave it. After that they [[Attention heads learn the hidden directions one after another in order of variance|pick up the varying directions of the signal one after another]], those of largest variance first.

**Redundant heads can cost something.** In this model more heads do not make up for a softmax that has to spend its attention somewhere.

![[Averaged softmax heads cannot reach zero loss when opposite signals are both likely]]

The source notes that this depends on the model: in in-context linear regression superfluous heads are asymptotically harmless ([[sagitova2026specialization]], Section V). After training, [[After training about one attention head per hidden direction is needed and the rest can be removed|about one head for each hidden direction]] has to be kept, and the others can be removed with little loss. So specialized and superfluous heads exist side by side in this model.

**Heads in different layers.** Here the roles are different from the start, because a head can only use what earlier layers have written.

- In a minimal two-layer model with one head in each layer, the parts of an induction head [[The formation time of an induction head grows as the square of the number of context pairs|form one after another]], the readout first and the previous-token step last, after a time that grows as the square of the number of pairs in the context. This is proved for three trained numbers. In a simplified model with frozen embeddings the order is similar: [[Key-query matrices learn to focus attention after the output matrix]].
- With three layers there are three ways to place an induction head. [[Which induction head wins depends on the initial strength of parts outside it|Which one forms]] depends on the starting strength of parts that the winning head does not use. So a rule that looks only at the winning heads at initialization does not predict the outcome.

**The number of heads that a task needs.** On a target that adds up several maxima over pairs of tokens, two-layer transformers with one head less than there are maxima, in either layer, [[A two-layer transformer needs D heads in each layer to learn a pairwise retrieval target|reach a larger error]]. This shows that heads divide the work when they must. What a layer can compute with a given number of heads is the question of [[Cost of replacing attention heads]].

**One parent for each head.** When every token depends on two or three earlier positions, a two-layer model with as many heads [[Heads of the first attention layer divide the parents of a token among themselves|ends with each head attending to a different one of them]]. This is seen in three examples. The authors start these runs from small random weights, because the symmetry between the heads has to be broken. They have [[Layerwise training writes a latent causal tree into the first attention layer|a theorem for one parent and one head]], and none for several.

**Heads whose roles are built in.** In a model that learns depth-first search, one head finds the next vertex and the other the way back. [[Two attention heads trained on one relabelled search learn depth-first search on every graph of that size|A theorem follows its training from the start to a small loss]], and it shows how the strengths of the two heads settle against each other. But the value maps are fixed, and they decide which head can do what. So this is not a case of specialization.

**Trained language models.** In GPT-2 small the heads that name the indirect object have [[A circuit of 26 attention heads implements indirect object identification in GPT-2 small|backup heads]], which take over when the first ones are removed. So a head can be redundant and still have a role that shows only after an ablation.

**The older analogue.** The hidden units of a [[Committee machine]] have the same symmetry. In [[One-pass SGD|online learning]] they [[A soft committee machine learns through a plateau before its units specialise|stay alike on a plateau and then specialise]]. With a fixed data set there is [[Committee machine specialization transition|a sample complexity below which the best estimator does not specialise]]. For attention heads trained on a fixed data set this page knows no such threshold.

## What a solution would have to show

1. **Definitions that travel.** A role and a redundancy of a head, defined from the function of the layer, which agree with overlaps in the planted model and can be measured in a trained transformer.
2. **A condition on the data.** In the averaged model heads separate when the signal varies in a direction orthogonal to its mean. A solution would name the property that plays this part for a wider family of tasks, and prove what happens when it is absent.
3. **A time, with its proof.** Even in the averaged model the time of order $\log d$ is proved only in part: the noise of SGD is controlled when the mean of the signal is zero, with constant probability, and the signal and the initialization must be small. The conjecture above asks for more, a deterministic limit of the rescaled time.
4. **Attraction, not only invariance.** Several results of this kind find a set of weights that training does not leave once it is in it. That does not say whether training from random weights comes close to the set, or stays close. The set of identical heads is a warning: it is invariant, and training starts near it, but it repels. For the [[Invariant manifold of inductive reasoning|invariant manifold of inductive reasoning]], in which each direction has a readable role, [[Exact gradient descent keeps a transformer in the invariant manifold of inductive reasoning|invariance is proved for exact gradients]]. That weights approach it is [[A small transformer trained by SGD lines up with the invariant manifold and grows four of its directions|seen in one small network]], and the authors say that they do not prove it. Two theorems that follow training to a solved task leave the question out, each in its own way.
   - For [[Layerwise training writes a latent causal tree into the first attention layer|a hidden tree of dependencies]] the start is a single point, which is symmetric, and the gradient is exact. The matrix of the second layer then keeps a symmetric form. The authors note that gradients from a finite sample do not preserve this form. Their sketch for finite data takes one large step in the second stage and so avoids following what happens to the asymmetric part.
   - For [[Two attention heads trained on one relabelled search learn depth-first search on every graph of that size|depth-first search]] the start is assumed to lie in the symmetric set, and [[The relabelling-symmetric weights of the search layer are invariant under gradient flow|the set is proved to be invariant]]. When the gradient is sampled, [[Training on sampled relabellings leaves the symmetric weights of the search layer and comes back|the weights leave the set and return]]. This looks like attraction, from a large distance. But it is a simulation, and its starts are inside the set. The same model also has a smaller invariant set that does not attract, the weights for which the backtracking head is silent. If all entries of all matrices start equal and the slope of the ReLU at zero is set to zero, exact training stays there for ever. An error as small as rounding is enough to leave.

   Original work of this wiki treats exact gradients and starts near zero, for every symmetry of the loss that preserves lengths. [[Small weights line up with a symmetric set if they grow along it, and the curvature across it decides whether they come closer|Small weights line up with a symmetric set at a fixed time]] if they grow along it, even if their distance to it grows. [[The curvature across a symmetric set where training ends decides whether small starts end there or leave|Where training ends]], positive curvature in all directions makes small starts end on the set, and negative curvature across it, with positive curvature along it, makes almost all of them leave its neighbourhood. In [[A small transformer lines up with the symmetry of its tokens by growing, and weight decay brings small starts onto the symmetric set|a small transformer]] the distance from two equal heads in the second layer grows several times more than the distance from weights that treat all tokens alike, and for the first layer it does not.

   The theorem that is still missing would say for a given architecture and task what this curvature is, cover starts that are not small and networks for which zero is a saddle point, and bound the effect of sampling noise over the whole of training.
5. **Several heads in several layers at once.** The results above that follow training over time have either many heads in one layer or one head in each layer. In a transformer the heads of one layer compete for a role while other layers change what the role is worth. No source here follows both.

## Approaches tried

- **Closed equations for the overlaps** ([[sagitova2026specialization]]). The heads are followed through a few overlaps with planted directions, as in the theory of committee machines. This gives the two phases and their order in time. It stops at one layer, without value matrices, with a fixed number of tokens, heads and directions. The late part of training, where heads are exchanged between directions, is seen only in numerics.
- **Equations for attention matrices of large rank** ([[xu2026highdimensional]]). When an attention matrix is not carried by a few directions and is trained through its query and key factors, its training needs [[SGD on a tied attention matrix follows an infinite hierarchy of spectral moments|infinitely many moments of its spectrum]], which [[Truncating the moment hierarchy of tied attention has an exponentially small error|a finite number approximates well]] when the weight decay is large. The framework contains several heads and layers. The statements on learning times are for [[Tied attention finds its teacher after order d squared log d samples|one trained matrix]], so they do not say when two heads separate.
- **Symmetries of the data** ([[musat2026invariant]], [[musat2025emergence]]). If relabelling the tokens does not change the data, the expected gradient keeps the weights in a set of low dimension, with separate directions for each step that a head can perform. This covers any number of heads and layers and all of training, for exact gradients. It gives no time and no rule for which directions grow. The time is known only after a further reduction to three parameters. In the model of depth-first search ([[ma2026transformers]]) the reduction leaves eight numbers, few enough to prove the rates at which they grow.
- **Training one layer at a time** ([[nichani2024transformers]]). If the first layer is trained while the second is kept small and fixed, its gradient has a simple form, and one can prove what it learns. The layers then cannot change each other's task while they learn, which is point 5 above. With several heads in the first layer, heads that start equal stay equal, so the method would need a start or a rule that tells them apart.
- **Head counts on a task with a known answer** ([[yu2026infoflow]]). Counting how many heads a trained transformer needs shows whether heads can share work. It is a statement on the end of training and says nothing on how the heads divide the work.
