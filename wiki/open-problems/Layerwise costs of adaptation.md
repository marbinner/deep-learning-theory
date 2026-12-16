---
type: open-problem
summary: "Given a budget of trainable parameters, which layers should change when the new task alters the input distribution but preserves the labels?"
home: "[[Open problems]]"
prerequisites: ["[[Covariate shift]]", "[[Fine-tuning theory]]"]
status: open
review: draft
---

> [!open]
> Given a fixed budget of trainable parameters, which layers of a pretrained network should be updated when adapting it to a new task whose input distribution is shifted but whose labels are preserved?

## The question

Let a network be pretrained on a source distribution and adapted to a target distribution whose input distribution differs while the conditional distribution of the label given the input stays the same, or while paired examples keep their labels, as in a label-preserving input shift (a form of [[Covariate shift]]). The adapter has a finite labeled target sample and may train at most a fixed budget of parameters. The question is which layers of the network those trainable parameters should belong to: for example, whether a budget is best spent on an early block near the input, a late block near the output, or a set of layers chosen by some measurable property of the shift and the network.

No source states this question as a precise conjecture. To make it precise one would have to specify the class of label-preserving input shifts, the architecture and depth, what counts against the parameter budget (individual parameters, whole layers, or contiguous blocks), the amount of target data, and whether the criterion is population target risk, out-of-distribution accuracy, or the error after a named optimizer. The existing results fix subsets of these choices and give partial answers in special settings.

## What is known

The closest systematic study is Lee et al. 2022, who introduce the following procedure and compare it with full fine-tuning on real and synthetic distribution shifts.

![[Surgical fine-tuning (definition)]]

The procedure tunes a chosen subset of layers and freezes the rest. Choosing the subset is the question; the source's experiments compare one contiguous block, the first three or last three blocks, the last layer, or all layers.

### Layer choice in two-layer networks

For two-layer ReLU networks, two propositions show that which layer can represent the target depends on where the shift acts. An invertible perturbation of the inputs that leaves the labels unchanged can be absorbed by the first layer, while fixing the pretrained first layer and changing only the readout can leave a positive target loss.

![[First-layer tuning can fit an invertible input perturbation that last-layer tuning cannot]]

The opposite happens for a change in the labels: scaling the labels with the inputs fixed can be absorbed by the last layer, while tuning only the first layer can fail.

![[Last-layer tuning can fit a scaled label that first-layer tuning cannot]]

The second proposition is a label change rather than the label-preserving input shift of the open problem. For two-layer linear networks with finite target data, the source also proves that a small target sample from a shift that adds orthogonal input directions can make first-layer tuning reach zero target loss while full fine-tuning has positive target loss throughout gradient flow.

![[First-layer tuning beats full fine-tuning with a small target sample under gradient flow]]

### Experiments on real distribution shifts

On nine image-classification and medical-imaging shifts, the source compares surgical fine-tuning of one block with full fine-tuning. Its reported pattern is that one block beats all layers on every domain, and that the best block is earlier for input-level shifts and later for feature-level and output-level shifts.

![[Single-block surgical fine-tuning outperforms full fine-tuning on real distribution shifts]]

To choose the block without knowing the shift type in advance, the source compares cross-validation over blocks, two gradient-based criteria and several regularization baselines. Cross-validation over blocks performs best but needs one fine-tuning run per block and a held-out target validation set; relative gradient norm (Auto-RGN) is the best criterion that needs only one fine-tuning run.

![[Cross-validation selects the best block while Auto-RGN is the best single-run layer selection criterion]]

### Related theory in a linear feature model

Earlier linear theory studies a different pair of extremes: [[Fine-tuning (definition)|fine-tuning]] all parameters of a two-layer linear feature extractor and head, versus [[Linear probing (definition)|linear probing]], which freezes the feature extractor and trains only the last layer. In that setting and for a label-preserving linear target with out-of-distribution inputs outside the training span, fine-tuning can distort the pretrained features and have a lower bound on its out-of-distribution error.

![[Out-of-distribution error of fine-tuning is bounded below by feature distortion]]

In the linear overparameterized setting, when the in-distribution data lie on a low-dimensional subspace, the out-of-distribution data lie outside the training span, the true feature space overlaps the data non-degenerately and the pretrained feature extractor is close to the true one, the out-of-distribution risk of linear probing is smaller than that of fine-tuning in the limit.

![[Linear probing has lower out-of-distribution error than fine-tuning when the pretrained features are good]]

These results concern freezing the entire feature extractor versus training all of it (Kumar et al. 2022, Section 3). The [[Fine-tuning theory|fine-tuning theory]] page gives the full statement and its other side, including when fine-tuning beats linear probing in distribution.

## What a solution would have to show

What the results above leave out is concrete:

- **Depth and nonlinearity.** The proved layer-choice results are for two-layer networks, with ReLU activations for the expressivity propositions and linear activations for the comparison of first-layer tuning with full fine-tuning.
- **Budget accounting.** The experiments compare one contiguous block, the first three or last three blocks, or the last layer against all layers, and Auto-RGN weights layers rather than enforcing a hard subset budget.
- **The class of label-preserving shifts.** The theory's invertible input perturbation and its equal mixture of a low-dimensional source subspace with an orthogonal subspace are special constructions. The nine empirical shifts include natural shifts and label-flipping or spurious-attribute tasks, which are not all pure label-preserving input shifts.
- **Finite target data and optimization.** The main theorem shows an existence construction under gradient flow; the experiments use Adam or SGD with learning-rate sweeps and early stopping on held-out target data.

No source states a precise conjecture with these choices fixed; the missing piece is a formal statement of the budgeted layer-selection problem and a proved characterization or a stated open conjecture for deeper nonlinear networks.

## Approaches tried

**Blockwise surgical fine-tuning** (Lee et al. 2022). Choosing one block of a pretrained ResNet or CLIP ViT-B/16 and freezing the rest reduces the number of trainable parameters and outperforms full fine-tuning on nine distribution shifts, with the best block tracking input-, feature- and output-level shifts. Two-layer constructions show that first-layer tuning can represent an invertible label-preserving input perturbation that last-layer tuning cannot, and that a small target sample can make first- and full fine-tuning diverge.

**Automatic layer selection** (Lee et al. 2022). Cross-validation over blocks selects a good block but needs a separate fine-tuning run for every block and a labeled target validation set. Auto-RGN sets per-tensor learning rates from normalized relative gradient norms in one run and matches or beats full fine-tuning on all seven tested domains, while Auto-SNR is less reliable. The source reports that Auto-RGN does not match cross-validation and lists better criteria and a general understanding of when a shift prefers a layer as future work.

**Last-layer probing versus full fine-tuning in linear models** (Kumar et al. 2022). Linear probing freezes the pretrained feature extractor and fits a head, which is the extreme choice of training only the last layer; analyzing its out-of-distribution risk against full fine-tuning shows feature distortion as a cost of moving the extractor when target data do not span all directions. The analysis is for a two-layer linear model (its main theorem does not require a well-specified target), and the authors list non-linear activations and different layerwise learning rates as open directions.
