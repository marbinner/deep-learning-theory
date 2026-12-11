---
type: definition
kind: object
family: trained-model
summary: "Cohere's 111B-parameter multilingual enterprise model: a decoder-only transformer that interleaves sliding-window and full attention 3:1, post-trained by merging six SFT and six RL experts."
axis: architecture
source: "[[cohere2025command]]"
locator: "Section 2.3, Figure 2"
# Release
developer: "Cohere"
released: 2025-03
open-weights: yes
license: "CC-BY-NC 4.0 with an acceptable use addendum"
modalities: [text]
config:
# Size
parameters: 111057580032
active-parameters:
layers:
width:
ffn-width:
head-dimension:
attention-heads:
key-value-heads:
vocabulary: 255000
context-length: 256000
tied-embeddings: yes
# Attention
token-mixer: ["[[Sliding-window attention]]", "[[Grouped-query attention]]"]
layer-pattern: "3 sliding-window : 1 full"
positional-encoding: ["[[RoPE]]", "[[NoPE]]"]
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization:
norm-placement:
connection:
# Pretraining
training-tokens:
optimizer:
schedule: "[[Linear decay]]"
batch-size:
precision: [fp32, bf16, fp8]
multi-token-prediction:
data: "Multilingual web text and code, internally generated synthetic data, human-annotated instruction-tuning data, and data from specialised vendors (Section 2.2)."
# Post-training
post-training: ["[[Direct preference optimization]]", "[[Identity preference optimization]]", "[[REINFORCE leave-one-out]]"]
reasoning-mode:
distilled-from:
review: draft
---

**Command A** is a 111,057,580,032-parameter decoder-only transformer of Cohere, built for enterprise use in 23 languages of global business, with its weights released under a non-commercial license (CC-BY-NC 4.0) on Hugging Face as `CohereLabs/c4ai-command-a-03-2025`. Its attention interleaves [[Sliding-window attention]] and full [[Multi-head attention]] layers in a 3:1 ratio, with [[Grouped-query attention]] throughout: each sliding-window layer carries [[RoPE]] positional embeddings and each full attention layer carries none ([[NoPE]]), and document masking keeps each sequence of a batch to itself. The feed-forward blocks use the [[SwiGLU]] activation, the input and output embedding matrices are shared, and the model has no bias terms; its vocabulary has 255,000 tokens and its context extends to 256,000 tokens. It is pretrained with FP32 master weights and optimiser states, casting weights to BF16 or FP8 for computation, and its cooldown linearly anneals the learning rate from $2.5 \times 10^{-4}$ to $1 \times 10^{-6}$ over 50,000 steps while the context grows from 8k to 256k tokens. Post-training is decentralised: an instruct model, then six SFT experts merged into an SFT soup, then six RL experts merged into an RL soup, then a polishing phase of best-of-N SFT, offline preference tuning ([[Direct preference optimization]], [[Identity preference optimization]], SLiC and SRPO) and online RLHF with the Contrastive Policy Gradient method, which in its on-policy form is [[REINFORCE leave-one-out]].

```quote
We use a decoder-only Transformer architecture (Vaswani et al., 2017) as depicted in Figure 2. We highlight
a few key architectural decisions below:
[...]
•Interleavedattentionlayers. Weuseinterleavedlayersofslidingwindowattentionandfullattention
in 3:1 ratio. Each sliding window layer uses Rotary Positional Embeddings (RoPE) (Su et al., 2021) and
every full attention layer uses No Positional Embeddings (NoPE) (Kazemnejad et al., 2023).
[...]
•GQA.We use grouped-query attention (GQA; (Ainslie et al., 2023)) to increase serving throughput.
We use document masking to ensure that each individual sequence in a batch can only attend to itself.
[...]
•Input and output embeddings. We share the input and output embedding matrices, which provides
a large reduction in memory requirements due to our large vocabulary size.
```

## Remarks

- The parameter count is the exact BF16 total of the released safetensors files, read from the Hugging Face API for `CohereLabs/c4ai-command-a-03-2025`; the report rounds it to 111B. The number of layers, the width, the feed-forward width, the head dimensions and the head counts are not disclosed in the report, and the configuration file on Hugging Face is gated, so they are left empty.
- The model card of the checkpoint states a 256K context window and a sliding-window attention window of 4096; the report itself states the 3:1 interleaving and the RoPE/NoPE split but not the window size, and extends the context to 256k only during the cooldown.
- The post-training property lists only the methods that have an entry of the catalogue. The report also uses supervised fine-tuning (with AdamW), the SLiC and SRPO preference objectives and the Contrastive Policy Gradient method offline; none of these has an entry in the `rl-algorithm` or `loss` families, so they are described here and not linked.
- The schedule property links [[Linear decay]] for the cooldown, the only learning-rate schedule the report discloses for pre-training; the report does not name the optimizer, batch size or number of training tokens of pre-training, and those properties are left empty.
