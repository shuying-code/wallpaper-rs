package com.shuying.wallpaperrs; // 声明包名

import android.content.Context; // 引入依赖 android.content.Context
import android.content.SharedPreferences; // 引入依赖 android.content.SharedPreferences

/**
 * Shared storage for the boot-autostart switch. The native UI writes it through
 * JNI and BootReceiver reads it after the device finishes booting.
 */
public final class AutostartSettings { // 定义类 AutostartSettings
    private static final String PREFS = "wallpaper_rs_settings"; // 赋值 private static final ...
    private static final String KEY_BOOT_AUTOSTART = "boot_autostart"; // 赋值 private static final ...

    private AutostartSettings() { // 执行语句
    } // 结束代码块

    public static void setEnabled(Context context, boolean enabled) { // 定义方法 setEnabled
        preferences(context) // 调用 preferences
                .edit() // 执行语句
                .putBoolean(KEY_BOOT_AUTOSTART, enabled) // 执行语句
                .commit(); // 执行语句
    } // 结束代码块

    public static boolean isEnabled(Context context) { // 定义方法 isEnabled
        return preferences(context).getBoolean(KEY_BOOT_AUTOSTART, false); // 返回结果
    } // 结束代码块

    private static SharedPreferences preferences(Context context) { // 定义方法 preferences
        return context.getSharedPreferences(PREFS, Context.MODE_PRIVATE); // 返回结果
    } // 结束代码块
} // 结束代码块
