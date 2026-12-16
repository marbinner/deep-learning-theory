---
type: phenomenon
summary: A residual network or a transformer loses little when one middle layer is removed or two neighbouring layers are swapped.
home: "[[Phenomena]]"
prerequisites: ["[[Residual connections]]", "[[Transformers]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A trained residual network or transformer loses little accuracy when one middle layer is removed or two neighbouring layers are swapped, though how much it loses depends on the model, the layer and the measure of performance.

**Layer redundancy** is the empirical observation that a trained deep network still works after part of its depth is changed: a residual block is removed from a residual network, a middle layer is skipped or two neighbouring layers are swapped in a pretrained transformer, or a block of deep layers is pruned from a language model. [[veit2016residual]] reported the effect in residual networks trained on [[CIFAR-10]] and [[ImageNet]], and [[sun2024transformer]] and [[gromov2024unreasonable]] reported versions of it in pretrained [[Transformers|transformers]]. It matters for compression, since a layer that can be removed without retraining saves computation, and for the theory of depth, since it says that the computation a trained network performs does not use every layer in the same way. The sources offer no theorem that bounds the loss from removing a layer; the observations are measurements, and the explanation is left open ([[veit2016residual]], Section 4; [[sun2024transformer]], Section 5; [[gromov2024unreasonable]], Section 5).

## The phenomenon

In a trained residual network, deleting one residual module at test time leaves the error nearly unchanged. The source compares a 110-layer residual network on CIFAR-10 with a 15-layer VGG network and reports that deleting any layer of VGG reduces its performance to chance, whereas deleting one residual module of the residual network has little effect; removing a downsampling block has a modest effect, and experiments on ImageNet show comparable results ([[veit2016residual]], Section 4.1).

![[Removing one residual block has little effect on a trained residual network]]

Reordering the blocks of the same residual network by swapping pairs of compatible blocks at test time also has a gradual effect: the error rises smoothly as the order departs from the trained order, measured by the Kendall tau rank correlation ([[veit2016residual]], Section 4.3).

![[Reordering residual blocks degrades a trained residual network smoothly]]

In pretrained transformers, the corresponding operation is to skip middle layers. The source sends the output of one layer directly to a later layer, leaving the first and last few layers in place, and reports that performance degrades gracefully for Llama 2 7B and BERT-Large (Section 3.2), with skipping early layers catastrophic for Llama 2 7B (Section 3.1, Figure 2).

![[Skipping middle layers of a pretrained transformer degrades performance gracefully]]

Switching the order of two neighbouring layers changes performance little in the middle of Llama 2 7B, on the Open-LAMBADA benchmark, with the first and last few layers again the exception ([[sun2024transformer]], Section 3.1).

![[Switching neighbouring middle layers of Llama 2 7B changes its predictions little]]

Removing whole blocks of deep layers from pretrained language models extends the observation to much larger models. After healing the mismatch at the next layer with QLoRA fine-tuning on [[C4]], question-answering accuracy on [[MMLU]] and [[BoolQ]] stays close to the unpruned model until a model-dependent fraction of layers is removed, at which point it falls to chance ([[gromov2024unreasonable]], Section 4.1).

![[Removing deep layers of pretrained language models leaves question answering robust up to a model-dependent fraction]]

The robustness is not uniform across measures. The same source reports that the next-token loss on C4 rises smoothly after healing and that, on Llama-2 70B, GSM8K and HellaSwag degrade with any pruning, while chain-of-thought MMLU keeps a flat region like MMLU without chain of thought ([[gromov2024unreasonable]], Sections 4.2 and 5).

![[Removing deep layers of pretrained language models degrades next-token loss and reasoning benchmarks]]

Finally, the test that one calls "redundant" matters. In the pretrained transformers of [[garcia2026swap]], for every tested model-pair combination, swapping two layers' positions perturbs the next-token distribution no more than replacing one layer's weights with the other's, and the two protocols can disagree about which layers are removable (Section 3.1, Remark 2).

![[Swapping two transformer layers perturbs the output less than replacing one]]

## The smallest model that shows it

The smallest object in which the question is posed is a single residual block: a stack of layers whose output is added to its input, so that deleting the residual function leaves the identity ([[Residual connection]]). The sources do not state a theorem for a smaller model. [[veit2016residual]] reads a stack of such blocks as a collection of paths, each of which either enters or skips each residual block, so that deleting one block removes the paths through it while leaving paths that skip it (Section 3); this is an interpretation of the architecture, not a bound on the change in output. [[gromov2024unreasonable]] state the analogous intuition for a transformer's residual stream: the output is a sum of the layer contributions, and a layer can be deleted without much change if the representation changes slowly from layer to layer, but they present this as a hypothesis rather than a proof (Section 3.1).

## Explanations

[[veit2016residual]], [[sun2024transformer]] and [[gromov2024unreasonable]] offer explanations, none of them proved, and [[garcia2026swap]] distinguishes two tests that are both called redundancy.

[[veit2016residual]] interprets the residual network as a collection of paths and proposes that the paths behave like an ensemble: deleting a layer removes some paths, and the error rises smoothly as the number of remaining paths falls (Sections 3 and 4.2). The paper presents this as an interpretation of its lesion study, not as a theorem.

[[sun2024transformer]] measures the cosine similarity of hidden states across layers and reports that the middle layers of Llama2 and BERT-Large are more similar to one another than to the first and last layers, which it reads as a shared representation space for the middle layers (Section 3.1). The paper suggests that residual connections during training may be what lets the layers share a representation, and leaves a full explanation to future work (Section 5).

[[gromov2024unreasonable]] proposes that the deeper layers are more similar to their neighbours than the shallow layers, so that removing a block of deep layers changes the representation at the next layer little; the paper measures angular distances between layer inputs and reports that the smallest distances are across deeper blocks, with blocks that include the final layer an exception (Sections 3.1 and 4.3). It also reports that a simple strategy of removing the deepest layers and healing performs comparably to its similarity-informed selection (Section 4.4).

[[garcia2026swap]] distinguishes two tests that are often both called redundancy: replacement asks whether one layer can substitute for another in place, and interchange asks whether two layers can be swapped in order. It reports that the two protocols need not agree and that the gap between them varies across models (Section 3.1 and Section 4.4). The paper presents these as two empirical output-grounded probes, not formal guarantees.

## How robust is it?

The observation has been reported in two families of architecture and at several scales. In residual networks, [[veit2016residual]] reports it on CIFAR-10 with a 110-layer network and on ImageNet with a 200-layer network, comparing against VGG; the effect is not zero, since removing downsampling blocks has a modest impact (Section 4.1). In transformers, [[sun2024transformer]] reports graceful degradation from skipping middle layers for Llama2-7B and BERT-Large and similar trends across Llama2-13B and 70B and Mistral-7B, while Pythia-6.9B is less robust to modifications, especially to layer order (Section 3.2, Appendix A.1 and Appendix A.5); its experiments leave the model frozen except for the BERT-Large GLUE evaluation, which includes a standard fine-tuning step, and the paper reports that reasoning and mathematical tasks are more sensitive to layer order than semantic tasks (Section 3.6). [[gromov2024unreasonable]] reports question-answering robustness for Llama-2, Qwen, Mistral-7B and Phi-2, with a threshold that depends on the model, and shows that the robustness does not extend to next-token loss or to GSM8K and HellaSwag (Sections 4.1, 4.2 and 5).

What counts as redundancy also depends on the test. [[garcia2026swap]] reports that swapping two layers' positions changes the output distribution at most as much as replacing one with the other across all its tested model-pair combinations, but that the two distances can diverge in which layers they rank as removable, and that on Qwen3-8B interchange-guided removal costs less than replacement-guided removal while on Llama-3.1-8B the two tie (Section 4.2, Tables 4 and 6). The inequality itself is an empirical observation on finite prompt sets, not a formal guarantee (Section 3.1).

## What is not understood

No source states a theorem that bounds the change in a network's output when a layer is removed or two layers are swapped, and the sources do not give a complete explanation of why the middle layers can be changed. [[sun2024transformer]] explicitly leaves a full explanation for future work and suggests residual connections as a possible cause to test (Section 5). [[gromov2024unreasonable]] asks why healing removes the sharp transition in the next-token loss but not in question-answering accuracy, which tasks degrade at which depth, and how pretraining affects the removable fraction (Section 5). [[veit2016residual]] offers the ensemble interpretation as an account and notes that depth remains an open question (Section 7).

[[sun2024transformer]], [[gromov2024unreasonable]] and [[garcia2026swap]] report that which layers are redundant varies with the model, the layer, the benchmark and the protocol used to test it ([[sun2024transformer]], Sections 3.1 and 3.2; [[gromov2024unreasonable]], Sections 4.1 and 5; [[garcia2026swap]], Section 4.2).
