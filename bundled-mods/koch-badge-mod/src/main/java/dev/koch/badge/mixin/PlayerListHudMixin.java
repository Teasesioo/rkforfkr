package dev.koch.badge.mixin;

import dev.koch.badge.KochBadgeClient;
import net.minecraft.client.gui.hud.PlayerListHud;
import net.minecraft.client.network.PlayerListEntry;
import net.minecraft.text.Text;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(PlayerListHud.class)
public class PlayerListHudMixin {
    @Inject(method = "getPlayerName", at = @At("RETURN"), cancellable = true)
    private void koch$addTabBadge(PlayerListEntry entry, CallbackInfoReturnable<Text> cir) {
        if (entry != null && entry.getProfile() != null && KochBadgeClient.hasBadge(entry.getProfile().getId())) {
            cir.setReturnValue(KochBadgeClient.prependBadge(cir.getReturnValue()));
        }
    }
}
