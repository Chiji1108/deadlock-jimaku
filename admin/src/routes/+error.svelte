<script lang="ts">
  import { page } from "$app/state";
</script>

<h2 class="text-lg font-semibold">{page.status}</h2>
<p class="text-sm text-muted-foreground">{page.error?.message}</p>
