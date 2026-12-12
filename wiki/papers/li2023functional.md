---
type: paper
title: "Functional Interpolation for Relative Positions improves Long Context Transformers"
authors: [Shanda Li, Chong You, Guru Guruganesh, Joshua Ainslie, Santiago Ontanon, Manzil Zaheer, Sumit Sanghai, Yiming Yang, Sanjiv Kumar, Srinadh Bhojanapalli]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2310.04418"
summary: Learns the relative-position bias of attention as a continuous function of the query and key positions, normalised by the query position, and finds lower perplexity than fixed biases at sequence lengths beyond the training length.
review: draft
---

## What it shows

- Introduces FIRE, a relative positional encoding in which the attention bias between a query at position $i_{\mathrm{q}}$ and a key at position $j_{\mathrm{k}}$ is a learnable continuous function $g$ of the ratio $(i_{\mathrm{q}} - j_{\mathrm{k}})/i_{\mathrm{q}}$ computed by a small multilayer perceptron (Section 3.1, Eq. (2)); the ratio lies in $[0,1]$ whatever the sequence length, so longer sequences interpolate the same function on a finer grid, the input staying inside the domain the MLP was trained on.
- Adds two transformations that do not limit what the function can learn: a concave map $\psi$ applied to both the numerator and the denominator to amplify the differences between nearby positions (Eq. (3)), and a learnable threshold $n_{\text{thr}}$ that switches progressive interpolation off for short sequences, whose bias is normalised by the constant $\psi(n_{\text{thr}})$ instead of the query position, where the paper's preliminary experiments found a marginal degradation in model performance for shorter sequences, which the paper attributes to the normalisation hiding the actual relative distances (Eq. (4)).
- Proves Theorem 3.1: for any sequence length $n_0$ there are a transformation $\psi$, a threshold and an MLP configuration (weights and activation function) whose bias equals that of T5's relative positional encoding, of ALiBi, of Kerple or of Sandwich on every pair $0 < j_{\mathrm{k}} \leq i_{\mathrm{q}} \leq n_0$, so FIRE can represent each of them; the proof is constructive and does not need a wide or deep network, and a hidden size of 32 suffices in the experiments.
- Reports that decoder-only models of 125M and 350M parameters pretrained on [[C4]] at 2048 tokens reach lower zero-shot perplexity than T5's relative encoding, ALiBi, Kerple, RoPE and NoPE on C4, arXiv and Github at the evaluation lengths from 512 to 8192, the gain being largest beyond the training length; at 8192 tokens the base model beats the best baseline, Kerple, by 2.28 perplexity points (21.24 against 23.52), and RoPE is strong in distribution but degrades quickly with length (Section 4.1, Figures 1, 2 and 7).
- Reports that on SCROLLS FIRE outperforms the baselines by over 1.0 point on average after fine-tuning (Section 4.2), that on GLUE/SuperGLUE it is on par with them (Section 4.4), and that the base-sized model, finetuned on NarrativeQA at 8192 tokens, answers NarrativeQA best at zero shot at every context length from 512 to 32768 (Section 4.3).
- Reports that a model with no positional encoding at all reaches strong length generalisation on small synthetic tasks, citing Kazemnejad et al. (2023), and that decoder-only transformers with a causal mask can learn positional information without an explicit encoding, citing Haviv et al. (2022) (Section 2.3).

> [!notation]
> - $i_{\mathrm{q}}$, $j_{\mathrm{k}}$ — the query and the key position, with $0 \leq j_{\mathrm{k}} \leq i_{\mathrm{q}}$ under a causal mask. The source writes `i` and `j`.
> - $b_{\text{rel}}(i_{\mathrm{q}}, j_{\mathrm{k}})$ — the attention bias of the encoding between the query at $i_{\mathrm{q}}$ and the key at $j_{\mathrm{k}}$, added to the score of the pair. The source writes `b(i,j)`.
> - $g$ — the multilayer perceptron FIRE learns, mapping a position ratio to a bias. The source writes `f_\theta`.
> - $\psi$ — the monotonically increasing map applied to the relative distance and to the normaliser; the source suggests a concave one, and in its experiments uses $\psi: x \mapsto \log(cx+1)$ with a learnable $c > 0$. The source writes $\psi$ and `c`.
> - $c$ — the learnable positive parameter of the log map $\psi: x \mapsto \log(cx+1)$ in the source's experiments. The source writes `c`.
> - $n_{\text{thr}}$ — the learnable threshold above which progressive interpolation is applied; below it the bias is normalised by the constant $\psi(n_{\text{thr}})$. The source writes `L`.
> - $n_0$ — a sequence length, for which Theorem 3.1 gives an equivalent encoding. The source writes `L_0`.

## Limits

- The comparison of positional encodings is on decoder-only models of up to 350M parameters pretrained on C4 at 2048 tokens; the paper does not report a model beyond that size, but it fine-tunes the 2048-token checkpoints at 8192 tokens on SCROLLS and NarrativeQA, and notes that finetuning is not the same as zero-shot long-context generalisation but measures the pretrained model's ability to adapt to longer inputs (footnote 6).
- Theorem 3.1 covers four named encodings and one sequence length at a time; it says FIRE can represent them, not that training finds a good bias.
- The perplexity comparison with YaRN is with the base-sized (125M) models the paper trains, and the paper notes that YaRN needs tuning on long sequences; the other methods are evaluated without any tuning.
- The paper's claim that decoder-only transformers learn positional information without an encoding is cited from Haviv et al. (2022) and Kazemnejad et al. (2023), not measured here.