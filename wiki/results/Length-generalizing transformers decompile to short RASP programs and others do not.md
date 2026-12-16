---
type: result
summary: Of the eight algorithmic tasks that showed length generalization the length-generalizing models decompile and the others do not; of the fourteen formal languages that showed it, decompilation succeeded on nine.
rigor: empirical
provenance: published
source: "[[huang2026decompiling]]"
locator: "Section 4, 'When does Decompilation succeed?'"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[Algorithmic reasoning tasks]]", "[[Trained to completion on the training distribution]]", "[[Loss on the answer tokens]]"]
unreported: [initialization]
uses: ["[[RASP (definition)]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
supports: ["[[RASP generalization conjecture]]"]
about: ["[[Length generalization]]"]
review: draft
---

Train small GPT-2-style transformers with absolute positional encodings on [[algorithmic reasoning tasks]] and formal languages, on inputs of length up to 50 and tested on lengths from 51 to 150 ([[Training on shorter sequences than the test sequences|trained on shorter sequences than tested]]). Decompile each trained model into a [[RASP (definition)|RASP]]-family program: reparameterize it as a D-RASP program with the same input–output map where it satisfies the Linear Layer Norm Assumption with exact equality (the paper's Theorem 3.2), then prune the components whose causal effect is negligible and call the extracted program causally faithful when its match accuracy on inputs of length at most 150 is at least 90%. Then: of the eight algorithmic tasks that showed length generalization at some hyperparameters, the length-generalizing models can be decompiled and the models that do not length-generalize could not be decompiled; of the fourteen formal languages that showed length generalization, decompilation succeeded on nine, and the three languages that did not show length generalization could not be decompiled. The source reads this as evidence that length-generalizing transformers internally implement short RASP programs.

```quote
Eight algorithmic tasks showed length generalization at least at some hyperparameters, three did not. Results (App. Table 1) show that the length-generalizing models can be decompiled, and models that do not length-generalize could not be decompiled. A similar trend is also observed for formal languages (App. Table 2). 14 languages showed length generalization; decompilation succeeded on 9 of them. 3 languages did not show length generalization, and decompilation failed.
```

## Method

The pipeline has two steps. Step 1 reparameterizes the transformer: a GPT-2-style transformer that satisfies the Linear Layer Norm Assumption with exact equality between the two sides of its condition translates into a D-RASP program with the same input–output map, explicitly obtained from the transformer's parameters (the paper's Theorem 3.2); the paper allows the assumption to hold approximately everywhere else. The program Theorem 3.2 guarantees is exponential in the size of the original transformer (its FAQ 11), which is why a simplification step is needed. Step 2 prunes the components whose causal effect is negligible by causal interventions, tracing a Pareto frontier of match accuracy against program length by varying sparsity coefficients, and simplifies learned components into primitives. The paper trains models at input lengths up to 50 and evaluates at lengths 51 to 150 with random offsets so that all position embeddings are trained; for each task it trains models with different numbers of layers and heads (1, 2 or 4), model dimensions (16, 64 or 256) and other hyperparameters, and keeps a representative model per task. The decompilation pipeline is run on inputs of length at most 150, and decompilation is declared successful when some extracted program has match accuracy at least 0.9 there, the shortest such program being selected (Section 4; Appendix D.2).

## Remarks

- The result is an observation about the models the pipeline was run on, not a theorem: the success criterion is a match accuracy of 0.9 on sampled inputs, and the paper itself says the method may fail even when a model implements a short D-RASP algorithm, for example if the Linear Layer Norm Assumption does not hold (its Section 6).
- The source reads the result as supporting the [[RASP generalization conjecture]] of [[zhou2023what]]: "Our results support and strengthen the RASP length generalization conjecture." It expects only length-generalizable models to be decompilable, following prior work it names as Zhou et al. (2024) and Huang et al. (2025) (its Section 4), and reads the inability to decompile the other models as "an interesting scientific insight about transformers" rather than a failure of the method (its Section 6).
- The architecture, random seed and training checkpoint all affect whether a model length-generalizes and so whether it decompiles (its Section 4); the extracted programs are often similar across seeds and sparsity penalties.
- The training lengths, the number of steps, the batch size and the stopping rule follow Huang et al. (2025); the optimizer (AdamW, weight decay 0.01) and the hyperparameter search over layers, heads, width, learning rate and dropout are the source's own (Appendix D.2 of the source). The objective is stated for both families of tasks: sequence prediction on the algorithmic problems, and a per-symbol validity label from the logits fed to a sigmoid on the formal languages (its Section 4). The initialization is not reported anywhere in the paper, so it is listed as unreported.
- The decompilation target is D-RASP, the paper's own dialect of [[RASP (definition)|RASP]], which differs from RASP in using softmax for aggregation and so allows non-uniform attention and attention over an unbounded number of positions (its Section 2). The paper's own comparison of dialects is of D-RASP with RASP, C-RASP and B-RASP; it does not mention the [[RASP-L program|RASP-L]] language.
- The paper's Section 6 states that the method may sometimes fail even when a model implements a short D-RASP algorithm, for example if the Linear Layer Norm Assumption does not hold or if the MLPs are not splittable, and that it empirically appears uncommon because the assumption tends to hold for length-generalizing models.