<script lang="ts">
  import { tick } from "svelte";
  import { copy } from "../copy";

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
    spoken,
    onrename,
  }: {
    /** 欄の id の頭（`{id}-{言語}`） */
    id: string;
    names: Names;
    spoken?: string;
    /** 欄の名前（「名前」「言葉」）。「名前（日本語）」のように出す */
    noun: string;
    /** 名前を替える。断ったら false */
    onrename: (lang: string, name: string) => boolean;
  } = $props();

  const primary = $derived(
    nameLanguages({
      micLanguage: spoken ?? panel.settings!.micLanguage,
      translateTo: panel.settings!.translateTo,
    }),
  );
  // 保存した名前は、マイクや翻訳先を後で変えても編集できる。
  let added = $state<string[]>([]);
  const languages = $derived([
    ...new Set([...primary, ...added, ...panel.languages.filter((lang) => !!names[lang])]),
  ]);
  const more = $derived(panel.languages.filter((lang) => !languages.includes(lang)));
  async function add(event: Event & { currentTarget: HTMLSelectElement }) {
    const code = event.currentTarget.value;
    if (!more.includes(code)) return;
    event.currentTarget.value = "";
    added.push(code);
    await tick();
    document.getElementById(`${id}-${code}`)?.focus();
  }
</script>

<!-- 見本と 2 列に並ぶと欄が狭くなるので、画面でなく欄の幅で 2 列にする -->
<div class="@container">
  <div class="grid gap-3 @sm:grid-cols-2">
    {#each languages as lang (lang)}
      {@const fallback = fallbackName(names, lang)}
      <Field.Field>
        <Field.Label for="{id}-{lang}"
          >{copy.profiles.nameField(noun, panel.label(lang))}</Field.Label
        >
        <Input
          id="{id}-{lang}"
          value={names[lang] ?? ""}
          {lang}
          maxlength={spoken ? undefined : 40}
          placeholder={fallback && copy.profiles.fallback(fallback)}
          onchange={(e) => {
            // 断られたら（名前を全部消した、もう入っている言葉）、欄を元の名前に戻す
            if (!onrename(lang, e.currentTarget.value)) e.currentTarget.value = names[lang] ?? "";
          }}
        />
      </Field.Field>
    {/each}
  </div>
  {#if more.length}
    <select
      aria-label={copy.profiles.addLanguage}
      class="mt-3 h-9 w-full min-w-0 max-w-xs rounded-lg border bg-card px-2 text-sm"
      value=""
      onchange={add}
    >
      <option value="" disabled>＋ {copy.profiles.addLanguage}</option>
      {#each more as lang (lang)}
        <option value={lang}>{panel.label(lang)}</option>
      {/each}
    </select>
  {/if}
</div>
