---
type: definition
kind: object
family: trained-model
aliases: [Qwen2.5 Omni 7B]
summary: "The Qwen team's open-weight end-to-end omni model of March 2025, which reads text, images, audio and video and writes text and streaming speech, with 10.7 billion parameters and a Thinker-Talker architecture."
axis: architecture
source: "[[xu2025qwen25]]"
locator: "Abstract, Section 2; configuration file"
# Release
developer: "Alibaba's Qwen team"
released: "2025-03"
open-weights: true
license: Apache 2.0
modalities: [text, image, audio, video]
config: https://huggingface.co/Qwen/Qwen2.5-Omni-7B/raw/main/config.json
# Size
parameters: 10732225440
active-parameters:
layers: 28
width: 3584
ffn-width: 18944
head-dimension: 128
attention-heads: 28
key-value-heads: 4
vocabulary: 152064
context-length: 32768
tied-embeddings: false
# Attention
token-mixer: "[[Grouped-query attention]]"
layer-pattern:
positional-encoding: "[[RoPE]]"
qk-norm:
# Feed-forward
activation: "[[SwiGLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers: 28
# Residual stream
normalization: "[[RMSNorm]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule:
batch-size:
precision:
multi-token-prediction:
data: "Text, image-text, video-text, video-audio, audio-text and text corpora, with the hierarchical tags replaced by natural language prompts as in Qwen2-Audio; the second pre-training stage adds 800 billion image and video tokens, 300 billion audio tokens and 100 billion video-with-audio tokens"
# Post-training
post-training: ["[[Direct preference optimization]]"]
reasoning-mode: none
distilled-from:
review: draft
---

**Qwen2.5-Omni-7B** is the Qwen team's end-to-end omni model, released with open weights under the Apache 2.0 licence: it perceives text, images, audio and video and generates text and natural speech at the same time, in a streaming manner ([[xu2025qwen25]], Abstract). The report gives it the Thinker-Talker architecture: the Thinker, a Transformer decoder with an audio encoder and an image encoder, produces the text, and the Talker, a dual-track autoregressive Transformer decoder, reads the high-dimensional representations of the Thinker and the text tokens it sampled and generates speech tokens; both are trained and inferred as one model, so that the whole architecture works as a single network ([[xu2025qwen25]], Sections 2.1 and 2.3). Positions are carried by TMRoPE, Time-aligned Multimodal RoPE, which deconstructs the rotary embedding into temporal, height and width components and gives one temporal ID to every 40 ms of audio, the video frames' temporal IDs being adjusted to their actual times so that one ID again corresponds to 40 ms, so that the audio and the video of one clip share a clock ([[xu2025qwen25]], Section 2.2). The configuration of the released weights records the Thinker as 28 blocks of width 3584, each holding [[Grouped-query attention]] with 28 query heads and 4 key and value heads of width 128, a dense feed-forward block of width 18944 under the [[SwiGLU]] activation, [[RMSNorm]] before each sub-block and a [[Residual connection]] around it, with a vocabulary of 152,064 tokens and a longest position of 32,768; the Talker has 24 blocks of width 896 over 12 query heads and 4 key and value heads of the same width 128. The released checkpoint holds 10,732,225,440 parameters in all, of which the Thinker is 8,931,813,888 and the Talker 1,351,360,256, the rest being the 449,051,296 parameters of the code-to-waveform decoder; the model card of the weights gives the total as 11B. Pre-training runs in three stages, the two encoders being trained first on a frozen LLM initialised from Qwen2.5, then all parameters on the multimodal data of the second stage, then long sequences of 32,768 tokens ([[xu2025qwen25]], Section 3). The Talker is trained in three stages, the second of which "utilized DPO (Rafailov et al., 2023) to enhance the stability of speech generation" ([[xu2025qwen25]], Section 4.3).

```quote
In this report, we present Qwen2.5-Omni, an end-to-end multimodal model designed to perceive diverse modalities, including text, images, audio, and video, while simultaneously generating text and natural speech responses in a streaming manner. [...] To concurrently generate text and speech while avoiding interference between the two modalities, we propose Thinker-Talker architecture. In this framework, Thinker functions as a large language model tasked with text generation, while Talker is a dual-track autoregressive model that directly utilizes the hidden representations from the Thinker to produce audio tokens as output.
```

## Remarks

- The numbers of the architecture are those of the configuration file of the released weights, at the address in `config`. They describe the Thinker, whose text model is 28 blocks of width 3584 with 28 query heads, 4 key and value heads, a feed-forward width of 18944, untied input and output embeddings and a longest position of 32,768. The report itself states no such number: it describes the Thinker only as "a Transformer decoder, accompanied by encoders for audio and image" (Section 2.1) and gives no layer count, no width and no head count for any part of the model, and no parameter count for the Thinker or the Talker; the one parameter count it gives is the vision encoder's, approximately 675 million (Section 2.2).
- `head-dimension` is 128, the configuration's `head_dim` for the Talker and, for the Thinker, the query projection's output width 3584 over the 28 query heads; the released weights agree, the query projection of a block being $3584 \times 3584$ and the key and value projections $512 \times 3584$, which is 4 heads of 128. The weights of the query, key and value projections carry a bias, as the weight names of the checkpoint list.
- The configuration gives no norm of the queries and keys before their product, and no source states one: the audio encoder is that of Qwen2-Audio and is initialised with Whisper-large-v3 (Sections 2.2 and 3), and neither Whisper's configuration nor its released weights carry a query or key norm; the released checkpoint's audio tower carries none either. `qk-norm` is left empty. Every block of the Thinker holds the same token mixer, [[Grouped-query attention]], so `layer-pattern` is left empty: the layers do not alternate.
- `layers`, `width`, `ffn-width`, `attention-heads`, `key-value-heads`, `head-dimension`, `vocabulary` and `tied-embeddings` describe the Thinker, the part that reads the input and writes the text; the catalogue has one row of these properties per model, and the numbers of the Talker are given in the body and here instead. `activation` is the [[SwiGLU]] of the Thinker's feed-forward blocks, whose gate and value projections are two separate matrices of width 18944 in the released weights; the Talker's feed-forward blocks have the same shape and the same `hidden_act`, and the report names no activation for either.
- The model is dense: no source gives any expert, routing or shared-expert count for it, so `experts`, `active-experts`, `shared-experts` and `routing` are left empty and `dense-layers` is all 28 blocks of the Thinker, every one of which holds one feed-forward block. `active-parameters` is left empty: the report gives no figure for the parameters that act on one token, and the model card's own summary of the model as an "Any-to-Any model with 11B parameters" names no activated count.
- `parameters` is the exact total of the released safetensors, 10,732,225,440, which the record of the model card on Hugging Face gives as the sum over the five weight files, 10,283,174,144 in bfloat16 and 449,051,296 in float32; the card's description rounds it to 11B. The Thinker, text blocks, input and output embeddings, audio encoder and vision encoder together, is 8,931,813,888, the Talker 1,351,360,256 and the code-to-waveform decoder 449,051,296. The name of the checkpoint says 7B and the report compares it with the 7B language models Qwen2-7B and Qwen2.5-7B and with the 7B Qwen2.5-VL-7B (Sections 5.1 and 5.1.1), but no source states a 7-billion parameter count for it.
- `vocabulary` is the configuration's `vocab_size`, 152,064, the padded number of rows of the input embedding matrix, whose released shape is $152064 \times 3584$. Section 2.2 of the report gives the tokenizer as "Qwen's tokenizer (Yang et al., 2024a), which applies byte-level byte-pair encoding with a vocabulary comprising 151,643 regular tokens"; the released `added_tokens.json` holds the 22 added tokens over them, ids 151,643 to 151,664, and the configuration's 152,064 is not their sum. The Talker has a vocabulary of its own, 8,448 tokens, the configuration's `vocab_size` for the Talker and the row count of its `codec_head`, over the codec vocabulary of `qwen-tts-tokenizer` that Section 2.3 names but does not size.
- `context-length` is 32,768, the configuration's `max_position_embeddings` for the Thinker and for the Talker and the `model_max_length` of the released tokenizer. Section 3 says that the maximum token length was limited to 8,192 in the first stages and then extended to 32,768 tokens in the last, which the configuration records.
- `positional-encoding` names [[RoPE]], the scheme the report builds on: TMRoPE is "Multimodal Rotary Position Embedding (M-RoPE) (Bai et al., 2023b) with absolute temporal positions" and is achieved "by deconstructing the original rotary embedding into three components: temporal, height, and width" (Section 2.2). The configuration records it as `rope_scaling` with `mrope_section` [16, 24, 24] and `rope_theta` 1,000,000, and the wiki holds no entry for the multimodal form or for TMRoPE, so the property names the scheme the two share.
- The report gives the pre-training data as "a diverse dataset that includes various types such as image-text, video-text, video-audio, audio-text and text corpus", with the hierarchical tags replaced by natural language prompts following Qwen2-Audio (Section 3), and the second stage as adding 800 billion image and video tokens, 300 billion audio tokens and 100 billion video-with-audio tokens. It gives no figure for the text tokens the model saw, so `training-tokens` is left empty rather than a sum of the multimodal figures, which are not a token count of one corpus.
- The report names no optimizer, no learning-rate schedule, no batch size and no numerical precision for any stage, so those properties are left empty. The released weights are in bfloat16 except the code-to-waveform decoder, which is in float32; that is the format of the checkpoint and not a statement about training. The report says nothing of a multi-token prediction, and `multi-token-prediction` is left empty rather than read a `no` into a silence.
- `post-training` names [[Direct preference optimization]], the one algorithm the report names: Section 4.3 says the second stage of the Talker "utilized DPO (Rafailov et al., 2023) to enhance the stability of speech generation" on pairs of generated speech ranked by word error rate and punctuation pause error. The report also describes instruction fine-tuning of the Thinker on ChatML-format data and a context-continuation stage and a multi-speaker stage of the Talker (Sections 4.2, 4.3) without naming their method; the catalogue has no entry of the families `post-training` takes for them, so they are named here and not in the property.
- `reasoning-mode` is `none`: the report says nothing of the model thinking at length before it answers, and the entry is the checkpoint as released. `distilled-from` is left empty; the report says the LLM component is initialised from the parameters of Qwen2.5 (Section 3), which is an initialization and not distillation from one model's outputs, and the catalogue has no value for it.
- The released checkpoint holds three further parts that the catalogue has no property for. The audio encoder of the Thinker takes the architecture of Qwen2-Audio's encoder (Section 2.2) and is initialised with the weights of Whisper-large-v3 (Section 3); the configuration gives it 32 layers of width 1280 with 20 heads, a feed-forward width of 5120, a 128-channel mel input and a projection to the model width, and the released weights hold 639,647,232 parameters of it. The vision encoder is the one of Qwen2.5-VL, which Section 2.2 gives as "based on the Vision Transformer (ViT) model with approximately 675 million parameters"; the configuration gives 32 blocks of width 1280, 16 heads, patches of 14 pixels over a temporal patch of 2, a feed-forward width of 3420 and a merger that reduces $2\times 2$ neighbouring tokens to one, and the released weights hold 676,550,144 parameters of it. The code-to-waveform decoder is a flow-matching diffusion transformer of 22 layers and width 1024 whose receptive field the report limits to 4 blocks, followed by BigVGAN (Sections 2.3 and 2.4); the wiki holds no entry for any of the three, and their sizes are named here.
- The report gives the audio input as resampled to 16 kHz and turned into a 128-channel mel-spectrogram with a window of 25 ms and a hop of 10 ms, and the audio encoder of Qwen2-Audio as making each frame of its representation correspond to roughly 40 ms of the original audio (Section 2.2); the released `preprocessor_config.json` agrees, a sampling rate of 16,000 and a feature size of 128. Video with audio is cut into chunks of 2 seconds with the visual representation in front of the audio one inside each chunk (Section 2.2), and the configuration records `seconds_per_chunk` 2 and `position_id_per_seconds` 25.
- The developer is named as the Qwen team: the report's byline is "Qwen Team" (page 1). The organisation page of the Qwen models on Hugging Face (https://huggingface.co/Qwen), under which the released weights sit, says Qwen "refers to the large language model family built by Alibaba Cloud": `developer` names Alibaba on that source.
- The licence is Apache 2.0: the model card's front matter names `license_name: apache-2.0` and points to the repository's `LICENSE`, which is the Apache License version 2.0. The `released` date is the month the weights went out: the repository of the released weights was created on Hugging Face on 2025-03-22, four days before the report appeared on arXiv on 2025-03-26.