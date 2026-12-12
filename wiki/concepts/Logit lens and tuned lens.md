---
type: concept
summary: "Reading the intermediate states of the residual stream through the unembedding."
home: "[[Interpretability]]"
prerequisites: ["[[Transformers]]", "[[Softmax language model]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A transformer's intermediate states can be decoded into distributions over the next token with the model's own unembedding: the logit lens does it with the read-out unchanged, and the tuned lens fits one affine map per layer so that the decoded distribution tracks the model's final one.

Every block of a decoder-only transformer adds its output to the residual stream, and every later block reads the whole sum. The state after block $l$ is therefore a partial version of the state the model finally reads out, and the **logit lens** and the **tuned lens** are two ways of asking what the model would answer from it. Both apply the model's own last layer normalization and unembedding, so both give a distribution over the vocabulary at every layer, and the distributions at the layers form what [[belrose2023tuned]] call the [[Prediction trajectory]]. Neither method is trained on the labels of a task: what it decodes is what the model would say, not what a classifier can read from the state, and [[belrose2023tuned]] train the tuned lens on the model's own output for that reason. The two differ in what they assume about the blocks they leave out, and that difference is the subject of this page.

## Intuition

The final logits of a pre-layer-norm transformer are the last state passed through a layer normalization and the unembedding matrix. [[belrose2023tuned]] write the model's output as a function of an arbitrary intermediate state by carrying the residual updates of the later blocks inside that read-out (their Eq. 2). The logit lens drops those updates: it reads the state at layer $l$ as it is, which is the same as assuming that every later block changes nothing. At the last layer the assumption is not an assumption at all, and the lens is the model; at every earlier layer it is wrong by whatever the later blocks add. The source reads the state before each block, so its plain version leaves the last block out; a variant that keeps it is what it uses for [[GPT-Neo]], and it evaluates BLOOM under both.

The size of that error is what separates the two lenses. [[belrose2023tuned]] give two reasons why dropping the updates is not harmless. The first is that zero is an arbitrary replacement for them: if a block learns to output a residual whose average is far from zero, the network can use that average as a bias term, and the state that the lens passes to the read-out is then outside the distribution the read-out was fitted to. The second is **representation drift**: hidden states contain a few dimensions of very high variance, distributed unevenly across layers, and the covariance matrices of the states at different depths drift apart, with the covariance at the final layer changing sharply relative to the earlier ones. A change of basis fitted at each layer is the source's remedy for that drift, which a fixed read-out cannot follow.

The tuned lens is that change of basis. For each layer it fits a matrix and a shift, applies them to the state before the model's read-out, and chooses them to minimize the Kullback–Leibler divergence between the decoded distribution and the distribution of the final layer, averaged over a slice of held-out text. Because the target is the model's own output and not a label, the fitted map is not rewarded for recovering information the model has not learned, which [[belrose2023tuned]] give as the reason to fit it this way rather than as a probe on ground-truth labels.

The same construction with either lens turns a forward pass into a sequence of distributions. [[halawi2023overthinking]] read the sequence on prompts of few-shot classification demonstrations and look for the layers at which the accuracies of the correct and the incorrect demonstrations diverge, and [[belrose2023tuned]] repeat the analysis with the tuned lens on models on which the logit lens does not work.

## The smallest model that shows it

There is no solvable model of the lens, because the lens is a measurement of a trained network rather than a network: its definition fixes what is read from a state and says nothing about what the state contains ([[Logit lens]]). [[belrose2023tuned]] apply it to pretrained transformers, from the GPT-2 family to GPT-NeoX-20B, and what the source writes down is that at the last layer the logit lens is the model ([[Logit lens]]), and that at an earlier layer it differs from the model by the contribution of the blocks it leaves out ([[belrose2023tuned]], Eq. 2).

That difference is what [[belrose2023tuned]] measure on GPT-Neo-2.7B and on two models released after the logit lens was introduced, and it is large enough to see in the top-1 token of the lens.

![[The logit lens gives no interpretable prediction on several pretrained models]]

The failures are not spread evenly over the models: [[belrose2023tuned]] report the logit lens working reasonably well on GPT-2 and failing on the GPT-Neo family and on BLOOM, and the failures are the reason a lens that costs one training run per model is worth having. The source reports the failure model by model and names no criterion for it; the property it does name is that the information the lens extracts varies from model to model and from layer to layer, which it gives as the reason the trajectory is hard to read.

## Formal statement

The two lenses differ in one place: what is applied to the state before the model's read-out. The logit lens applies nothing, and the tuned lens applies an affine map fitted at that layer. Both then apply the same layer normalization and the same unembedding, so the two distributions are on the same scale and can be compared layer by layer ([[belrose2023tuned]], Eq. 3 and Eq. 8).

![[Logit lens]]

![[Tuned lens]]

The tuned lens extends the logit lens in one direction: the identity map is one of the affine maps it searches over, so a fitted lens can be no worse than the logit lens at the layer it was fitted to, up to the error of the fit. [[belrose2023tuned]] initialize every translator at the identity, so the fitted lens starts from the logit lens and moves away from it only where the data say the move lowers the divergence.

![[Prediction trajectory]]

Read as a trajectory, the lens is a claim about the order in which the model decides, and [[belrose2023tuned]] introduce it as the model's prediction refined layer by layer: the distribution at an early layer is what the model would answer if the computation stopped there, and the change from one layer to the next is what the next block contributes. The source reports the claim as measured: the sequence of distributions exhibits a strong tendency to converge smoothly to the final output distribution, with each successive layer achieving lower perplexity ([[belrose2023tuned]]). The definition makes the claim measurable; the next section takes up what has been measured.

## Evidence and limits

The measurements of [[belrose2023tuned]] are of three kinds: how far the decoded distribution is from the model's final one, whether the directions that the lens uses are the directions the model uses, and what the trajectory says about a model's behaviour on a task.

The first kind is the bias of the lens. Averaged over positions and sequences, the logit lens puts more probability on some tokens than the final layer does, and [[belrose2023tuned]] measure the difference by a divergence between the two averaged distributions.

![[The logit lens is biased away from the final-layer distribution]]

The second kind is the comparison of the two lenses on the same text. The tuned lens is the better estimate of the final layer by both measures [[belrose2023tuned]] report.

![[The tuned lens predicts the final layer better than the logit lens]]

[[belrose2023tuned]] note that a probe can be a good predictor of an output while relying on features that have nothing to do with the model's performance, and they test the corresponding question for the tuned lens directly: they find the directions whose erasure moves the lens most, and then erase the same directions in the model.

![[Directions that matter to the tuned lens matter to the model]]

The third kind is the use of the trajectory to locate a behaviour in the layers. [[halawi2023overthinking]] prompt pretrained models with few-shot demonstrations whose labels are wrong, read the prediction for the query from every layer, and ask where the wrong labels take effect.

![[Permuted-label few-shot classification]]

![[Overthinking]]

![[Early-layer predictions are more accurate than the final layer under false demonstrations]]

In that finding the later layers of a model make its answer worse; [[halawi2023overthinking]] use it to locate the attention heads that carry the effect, which is the subject of [[Circuits and mechanistic interpretability]].

The evidence has limits that the sources state. Both papers observe released checkpoints, and neither reports how the models were initialized, so nothing here is a claim about initialization; [[halawi2023overthinking]] report that overthinking is not a result of undertraining, and support this with Llama2-7B, which was trained using the scaling laws of Hoffmann et al. (2022) and whose prediction at layer 19 still beats the full model on all fourteen datasets. The causal test of [[belrose2023tuned]] is a correlation of influences at one layer of one model, with the same comparison at other layers in its appendix, and it shows that the lens and the model agree on which directions matter, not that the lens recovers the computation between them. The tuned lens needs a training run per model, and a later version of the same paper reports that the lenses of its earlier versions were undertrained, so the reported tuned-lens numbers are those of undertrained lenses; the paper did not re-do all of its experiments with lenses trained using [[Muon]]. [[halawi2023overthinking]] report the answer from layer 16 of GPT-J and from layer 19 of Llama2-7B and do not state a rule for choosing the layer, so the size of the gain is not known in advance for a model that has not been measured, and its account of the cause, the false induction heads, is offered as a possible mechanism and tested by ablation on five heads.

There is also a limit that belongs to the construction rather than to the experiments. A lens says what the model would answer from a state, and a state that would answer correctly is not thereby a state that the model uses: whether the later blocks read the answer that an early layer contains is exactly the question that the causal test asks, and the first test answers it for directions (Section 4.1), while the second intervenes on a subspace of them and reports that the stimulus of the tuned lens is more aligned with the response of the model at every layer than the stimulus of the logit lens is (Section 4.2). Nothing in the two papers shows that the intermediate distributions are the model's beliefs in any stronger sense, and [[belrose2023tuned]] say that a biased lens cannot be read as a belief that updates in response to evidence.

## Relation to other ideas

**Probing.** A probe is a classifier trained on a task's labels to read information out of a state. The lenses read the model's own next-token distribution instead, and the tuned lens is fitted with that distribution as a soft target, which [[belrose2023tuned]] say prevents the probe from learning information beyond what the model has learned. The relation to [[Probing]] is one the source draws itself, and the causal test above is the answer it gives to the concern that a probe can rely on features the model does not use.

**Circuits.** A circuit account names components and the interactions between them, and is checked by ablating the components ([[Circuits and mechanistic interpretability]]). A lens names no component: it reads one state at a time and reports a distribution, so it locates a behaviour in depth without saying which heads or neurons produce it. [[halawi2023overthinking]] use the lens to find the layers and then look for heads within them, which is the division of labour between the two methods.

**Model stitching.** The tuned lens can be read as stitching an intermediate layer onto the unembedding with an affine map in between, the operation that joins the bottom of one pretrained network to the top of another; [[belrose2023tuned]] make that comparison, and the success of the lens is evidence that the same operation works between the layers of one model.

**Early exiting.** Reading a prediction from an early layer is what an early-exit network does at inference; [[halawi2023overthinking]] place the logit lens in that literature, note that most early exiting methods modify the training process or train extra probes to decode intermediate states while the logit lens needs no extra training, and use it to study the computation rather than to save computation.

**The linear representation hypothesis.** The lens reads the residual stream in the basis of the unembedding, so a direction in the stream is summarized by the tokens whose unembedding vectors it aligns with ([[belrose2023tuned]], Eq. 3). Whether concepts are directions in that space is the claim of the [[Linear representation hypothesis]], which the lens does not test.
