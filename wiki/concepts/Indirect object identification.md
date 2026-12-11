---
type: concept
summary: "The circuit of attention heads with which a small language model completes a sentence with the right name."
home: "[[Interpretability]]"
prerequisites: ["[[Transformers]]", "[[Circuits and mechanistic interpretability]]", "[[Induction head]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In GPT-2 small, a decoder-only transformer of 12 layers and 12 attention heads per layer, a circuit of 26 attention heads in seven classes carries out most of the [[Indirect object identification task]] — of the two names in the sentence, it predicts the one that is not the repeated subject — reaching 87% of the model's mean logit difference, while failing the strongest test of completeness.

**Indirect object identification** (IOI) is the sentence-completion task that [[wang2023interpretability]] use as the setting of their circuit analysis: from a sentence such as "When Mary and John went to the store, John gave a drink to", the model must predict the name of the indirect object, "Mary", rather than that of the subject, "John". The task matters in the history of mechanistic interpretability because it is a natural-language behaviour, not a synthetic one, that was reverse-engineered end to end in a pretrained language model: [[wang2023interpretability]] call their investigation, to their knowledge, the largest end-to-end attempt at reverse-engineering a natural behaviour "in the wild" in a language model. The page is about the task, the circuit that the paper finds for it in GPT-2 small, how the circuit is found and tested, and what the tests leave open.

## Intuition

The task has an algorithm that a person can state. Of the names in the sentence, the subject occurs twice and the indirect object once, so the prediction rule is, in the paper's words: identify all previous names in the sentence, remove the names that are duplicated, and output the remaining name. In "When Mary and John went to the store, John gave a drink to", the names are Mary, John and John; John is the duplicated name; Mary is what is left, and Mary is what the model should predict.

![[Indirect object identification task]]

The circuit implements this algorithm in three steps, with three major classes of heads, plus a fourth family that writes in the opposite direction and three minor classes that support the three ([[wang2023interpretability]], Section 3):

- **Duplicate Token Heads** identify tokens that have already appeared. They are active at the second occurrence of the subject, $S_2$, attend primarily to the first occurrence, $S_1$, and write the position of the duplicate token, signalling that a token has been repeated.
- **S-Inhibition Heads** remove the duplicate from the attention of the output heads. They are active at the end of the sentence, attend to $S_2$, and write into the query of the Name Mover Heads, inhibiting their attention to the $S_1$ and $S_2$ tokens.
- **Name Mover Heads** output the remaining name. They are active at the end of the sentence, attend to the previous names in it, and copy the names they attend to; because of the S-Inhibition Heads, they attend to the indirect object over the two occurrences of the subject.
- **Negative Name Mover Heads** write in the opposite direction of the Name Mover Heads, decreasing the confidence of the prediction; the paper speculates that they help the model "hedge" against a high cross-entropy loss when it makes mistakes.
- **Previous Token Heads** copy information about the subject token to the token after it, $S_1+1$; **Induction Heads** then perform the same role as the Duplicate Token Heads through the induction mechanism, and their output serves both as a pointer to $S_1$ and as the signal that the subject is duplicated; **Backup Name Mover Heads** do not normally move the indirect object, but take on that role when the Name Mover Heads are knocked out.

The three major classes map onto the three steps of the algorithm: duplicate detection marks the subject, inhibition clears it out of the way, and copying writes the remaining name into the output. The information is carried by the residual stream, which every layer reads from and writes to, so a head of one layer can shape the attention of a head of a later one; the paper draws the circuit as a graph of heads, with query and output arrows showing which residual streams a head writes to and key and value arrows which it reads from.

Measured against the whole model, GPT-2 small has a mean logit difference of 3.56 on the task and predicts the indirect object over the subject 99.3% of the time; the circuit, with every node outside it removed by mean ablation, falls short of the model by 0.46, or 13% of that value, so it achieves 87% of the model's performance.

## The smallest model that shows it

The model the paper studies is GPT-2 small: it says its number of parameters is orders of magnitude away from state-of-the-art transformer language models, calls scaling this approach to those models a future challenge, and reports only a preliminary analysis of GPT-2 medium, where a sparse set of heads directly influences the logits but not all of them attend to the two names. The page sits with [[Circuits and mechanistic interpretability]], which collects the accounts of reverse-engineered behaviours in the wiki, and this page is the account of indirect object identification itself.

What the account adds to the general picture is that a known mechanism is put to an unexpected use. [[olsson2022induction]] defined the [[Induction head]] by its behaviour on repeated random token sequences and connected it to in-context learning; in the IOI circuit, the Induction Heads do not complete a pattern for the next token. They attend from $S_2$ to $S_1+1$ — the token after the first occurrence of the subject, which the Previous Token Heads wrote information about — and their output is used as a positional signal for the S-Inhibition Heads, one of the two signals that make the Name Mover Heads avoid $S_1$. The paper says that this is a different function from the one induction heads were described with in their original discovery, and that it did not investigate how the mechanism is implemented.

## Formal statement

The task is defined by [[wang2023interpretability]] and is the setting both results on this page hold under.

![[Indirect object identification task]]

The main finding is the circuit itself: 26 attention heads, 1.1% of the (head, token position) pairs of GPT-2 small, in seven classes, carrying out most of the task, with every node of the circuit non-irrelevant and the circuit faithful but not complete under the strongest test the paper applies. The circuit reaches 87% of the model's mean logit difference of 3.56, falling short by 0.46.

![[A circuit of 26 attention heads implements indirect object identification in GPT-2 small]]

The paper measures the quality of an account by three criteria, defined on the mean logit difference of a circuit. **Faithfulness** is that the circuit performs the task about as well as the whole model. **Completeness** is that, for every subset of the circuit's nodes, the circuit and the whole model still agree after that subset is knocked out of both. **Minimality** is that, for every node of the circuit, there is a set of other nodes whose removal lets the removal of that node itself be measured: the score is how much the circuit's performance recovers when the node is taken out together with the set, and a high score means the node was needed. The circuit passes faithfulness and minimality and fails completeness under the greedy test, as the [[Circuits and mechanistic interpretability]] page describes.

A second result is that the discovery of the circuit can be partly automated. [[conmy2023towards]] systematize the workflow — choose a behaviour, a dataset and a metric; choose a granularity and so a computational graph; prune edges with patching experiments until the subgraph is as small as it can be — and automate the last step with **Automatic Circuit DisCovery** (ACDC), which visits the nodes from output to input and removes an edge whenever the KL divergence between the whole model's predictions and those of the remaining subgraph rises by less than a threshold.

![[Automated circuit discovery recovers the IOI circuit better than baselines]]

## Evidence and limits

The evidence is causal intervention, of three kinds. **Path patching**, introduced by the paper, replaces the activations of one head along all its direct paths to a set of downstream components with those from a counterfactual input, and measures the effect on the mean logit difference; the counterfactual is a sentence from the same templates with three unrelated random names instead of the two names of the task, a distribution the paper writes `p_ABC`. The circuit is traced back from the logits step by step: first the heads that directly affect the logits, then the heads that affect their queries, then the heads that affect the values behind the inhibition. Each head class is then characterised by its attention patterns, by projections of head outputs onto the unembedding directions of the two names, and by a **copy score**, the fraction of samples in which the name a head attends to is in the top five logits after applying its output-value matrix; the three Name Mover Heads have a copy score above 95%, against less than 20% for an average head. The function of the circuit is defined by **mean ablation**: every node outside it is replaced by its mean activation over samples of the same template.

The account has limits that the paper itself states.

- **Completeness.** Under random or class-sized knockouts of its nodes, the incompleteness score of the circuit stays small, but a greedy search finds sets of nodes for which the circuit and the whole model still differ after the knockout, by up to 87% of the original logit difference. The greedily found sets were usually not semantically interpretable, mixing heads from several classes, so the paper cannot say what the account misses.
- **Redundancy.** Knocking out all Name Mover Heads at once leaves the circuit working, with a 5% drop in logit difference: Backup Name Mover Heads take over the role. The account of a behaviour therefore depends on which components are knocked out, and the paper attributes the compensation to dropout during training only as a hypothesis.
- **Coverage.** The interventions cover attention heads only. Knocking out each MLP on its own leaves task performance good except for the first layer, but knocking out all MLPs after the first layer makes the model unable to perform the task; their role is left open, as are the attention patterns of the S-Inhibition Heads.
- **Scale.** The analysis is of GPT-2 small, 12 layers and 12 heads per layer; the paper reports only a preliminary analysis of GPT-2 medium, where a sparse set of heads directly influences the logits but not all of them attend to the two names.
- **The score of automated discovery.** The ground truth that [[conmy2023towards]] score ACDC against is the circuit reported by the earlier authors, which they say is likely to contain extraneous edges and to miss important ones, so the comparison has no independent standard. ACDC itself is reported to be sensitive to the corrupted distribution and to fail at some settings.
- **A downstream use.** The paper builds adversarial examples from the circuit: passages in which both the subject and the indirect object occur twice, such as "John and Mary went to the store. Mary had a good day. John gave a bottle of milk to", lower the mean logit difference from 3.55 to 1.23 and make the model predict the subject 23.4% of the time; a control in which the middle sentence contains S instead of IO, so that S appears three times, leaves the logit difference higher than on the task. The paper cautions that the examples are simple enough to have been found without the circuit, and that the mechanism behind them is not fully understood.

## Relation to other ideas

- **Circuits.** The account is an instance of the project described on [[Circuits and mechanistic interpretability]], and is the one in the wiki that applies all three validation criteria to a natural-language task; the definitions of [[Circuit]] and of the task are both the paper's.
- **Induction heads.** The Induction Heads of the circuit are the heads [[olsson2022induction]] defined, used here in a role the original description does not cover; the Previous Token Heads are the heads that feed them. See [[Induction heads]].
- **Automated discovery.** The ACDC result connects the account to [[Automated circuit discovery]], the planned page on finding circuits by systematic intervention.
- **Superposition and features.** A circuit at the granularity of components is one description of a computation; at the granularity of features, directions in activation space, the same computation may be described differently, because a network can represent more features than it has dimensions by giving the features non-orthogonal directions ([[elhage2022superposition]], as [[Superposition]] describes it). See [[Superposition]].
