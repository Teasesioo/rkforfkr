package dev.koch.badge;

import net.fabricmc.api.ClientModInitializer;
import net.minecraft.client.MinecraftClient;
import net.minecraft.text.MutableText;
import net.minecraft.text.Style;
import net.minecraft.text.Text;

import java.util.Set;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;

public class KochBadgeClient implements ClientModInitializer {
    /**
     * UUID других игроков, которые сейчас играют через koch launcher.
     * Можно пополнять с твоего API-сервера (HTTP GET -> список UUID).
     */
    public static final Set<UUID> KOCH_USERS = ConcurrentHashMap.newKeySet();

    // Цвет буквы "k" (голубой из палитры koch)
    public static final int BADGE_COLOR = 0x38BDF8;

    @Override
    public void onInitializeClient() {
        // Инициализация клиентского мода koch Badge
    }

    public static boolean hasBadge(UUID uuid) {
        MinecraftClient client = MinecraftClient.getInstance();
        if (client.player != null && client.player.getUuid().equals(uuid)) {
            return true;
        }
        return KOCH_USERS.contains(uuid);
    }

    public static Text prependBadge(Text original) {
        MutableText badge = Text.literal("k ")
                .setStyle(Style.EMPTY.withColor(BADGE_COLOR).withBold(true));
        return badge.append(original.copy());
    }
}
