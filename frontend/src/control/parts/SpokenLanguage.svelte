<script lang="ts">
  import { changeSpeaker } from "../../lib/caption-languages";
  import { panel } from "../panel.svelte";
  import { copy } from "../copy";
  import LanguageSelect from "./LanguageSelect.svelte";
</script>

<label class="field-label">
  {copy.studio.speaking}
  <LanguageSelect
    label={copy.studio.speaking}
    value={panel.settings!.micLanguage}
    onchange={(next) => panel.update((settings) => changeSpeaker(settings, next))}
  />
</label>
