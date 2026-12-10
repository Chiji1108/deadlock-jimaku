<script lang="ts">
  // 人や用語の名前を、言語ごとに入れる欄。話す言語・英語・翻訳先の欄が並ぶ（`nameLanguages`）。
  // 入れていない言語の欄には、字幕に出る名前を薄く出す（全部の言語を埋めなくてよいと分かる）
  import * as Field from "$lib/components/ui/field";
  import { Input } from "$lib/components/ui/input";
  import { fallbackName, nameLanguages, type Names } from "../../lib/names";
  import { panel } from "../panel.svelte";

  let {
    id,
    names,
    noun,
    onrename,
  }: {
    /** 欄の id の頭（`{id}-{言語}`） */
    id: string;
    names: Names;
    /** 欄の名前（「名前」「言葉」）。「名前（日本語）」のように出す */
    noun: string;
    /** 名前を替える。断ったら false */
    onrename: (lang: string, name: string) => boolean;
  } = $props();

  const languages = $derived(nameLanguages(panel.settings!));
  const languageNames = new Intl.DisplayNames(["ja"], { type: "language" });
</script>

<!-- 見本と 2 列に並ぶと欄が狭くなるので、画面でなく欄の幅で 2 列にする -->
<div class="@container">
  <div class="grid gap-3 @sm:grid-cols-2">
    {#each languages as lang (lang)}
      {@const fallback = fallbackName(names, lang)}
      <Field.Field>
        <Field.Label for="{id}-{lang}">{noun}（{languageNames.of(lang) ?? lang}）</Field.Label>
        <Input
          id="{id}-{lang}"
          value={names[lang] ?? ""}
          placeholder={fallback && `空なら「${fallback}」`}
          onchange={(e) => {
            // 断られたら（名前を全部消した、もう入っている言葉）、欄を元の名前に戻す
            if (!onrename(lang, e.currentTarget.value)) e.currentTarget.value = names[lang] ?? "";
          }}
        />
      </Field.Field>
    {/each}
  </div>
</div>
