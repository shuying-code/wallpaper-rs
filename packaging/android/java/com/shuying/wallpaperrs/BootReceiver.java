package com.shuying.wallpaperrs; // 声明包名

import android.app.Notification; // 引入依赖 android.app.Notification
import android.app.NotificationChannel; // 引入依赖 android.app.NotificationChannel
import android.app.NotificationManager; // 引入依赖 android.app.NotificationManager
import android.app.PendingIntent; // 引入依赖 android.app.PendingIntent
import android.content.BroadcastReceiver; // 引入依赖 android.content.BroadcastReceiver
import android.content.Context; // 引入依赖 android.content.Context
import android.content.Intent; // 引入依赖 android.content.Intent
import android.os.Build; // 引入依赖 android.os.Build
import android.util.Log; // 引入依赖 android.util.Log

/**
 * Starts the wallpaper app after boot when the user enabled the option.
 *
 * Android 10+ and several phone vendors may reject a background Activity
 * launch. In that case we leave a tappable notification instead of failing
 * silently.
 */
public final class BootReceiver extends BroadcastReceiver { // 定义类 BootReceiver
    private static final String TAG = "WallpaperStudio"; // 赋值 private static final ...
    private static final String CHANNEL_ID = "boot_autostart"; // 赋值 private static final ...
    private static final int NOTIFICATION_ID = 0x5751; // 赋值 private static final ...

    @Override // 注解/属性标记
    public void onReceive(Context context, Intent intent) { // 定义方法 onReceive
        String action = intent == null ? null : intent.getAction(); // 赋值 String action
        if (!Intent.ACTION_BOOT_COMPLETED.equals(action) // 条件判断
                && !"android.intent.action.QUICKBOOT_POWERON".equals(action) // 执行语句
                && !"com.htc.intent.action.QUICKBOOT_POWERON".equals(action)) { // 执行语句
            return; // 返回结果
        } // 结束代码块
        if (!AutostartSettings.isEnabled(context)) { // 条件判断
            return; // 返回结果
        } // 结束代码块

        Intent launch = context.getPackageManager() // 赋值 Intent launch
                .getLaunchIntentForPackage(context.getPackageName()); // 执行语句
        if (launch != null) { // 条件判断
            // Android 10+ may silently ignore a background Activity launch.（中文说明）
            // Post the tappable fallback first; the app cancels it on startup.（中文说明：回退）
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) { // 条件判断
                postOpenNotification(context); // 调用 postOpenNotification
            } // 结束代码块
            launch.addFlags( // 执行语句
                    Intent.FLAG_ACTIVITY_NEW_TASK // 执行语句
                            | Intent.FLAG_ACTIVITY_CLEAR_TOP // 执行语句
                            | Intent.FLAG_ACTIVITY_SINGLE_TOP); // 执行语句
            try { // 异常捕获块
                context.startActivity(launch); // 执行语句
                Log.i(TAG, "boot autostart: activity launch requested"); // 执行语句
                return; // 返回结果
            } catch (RuntimeException error) { // 捕获并处理异常
                Log.w(TAG, "boot autostart: background activity launch rejected", error); // 执行语句
            } // 结束代码块
        } // 结束代码块

        postOpenNotification(context); // 调用 postOpenNotification
    } // 结束代码块

    /** Remove the boot fallback after the application window has started. */
    public static void clearBootNotification(Context context) { // 定义方法 clearBootNotification
        NotificationManager manager = // 执行语句
                (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE); // 执行语句
        if (manager != null) { // 条件判断
            manager.cancel(NOTIFICATION_ID); // 执行语句
        } // 结束代码块
    } // 结束代码块

    private void postOpenNotification(Context context) { // 定义方法 postOpenNotification
        NotificationManager manager = // 执行语句
                (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE); // 执行语句
        if (manager == null) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) { // 条件判断
            NotificationChannel channel = new NotificationChannel( // 赋值 NotificationChannel c...
                    CHANNEL_ID, // 执行语句
                    "开机启动", // 执行语句
                    NotificationManager.IMPORTANCE_DEFAULT); // 执行语句
            manager.createNotificationChannel(channel); // 执行语句
        } // 结束代码块

        Intent launch = context.getPackageManager() // 赋值 Intent launch
                .getLaunchIntentForPackage(context.getPackageName()); // 执行语句
        if (launch == null) { // 条件判断
            return; // 返回结果
        } // 结束代码块
        launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TOP); // 执行语句
        PendingIntent contentIntent = PendingIntent.getActivity( // 赋值 PendingIntent content...
                context, // 执行语句
                0, // 执行语句
                launch, // 执行语句
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE); // 执行语句

        Notification.Builder builder = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O // 赋值 Notification.Builder ...
                ? new Notification.Builder(context, CHANNEL_ID) // 执行语句
                : new Notification.Builder(context); // 执行语句
        builder.setSmallIcon(android.R.drawable.ic_menu_gallery) // 执行语句
                .setContentTitle("Wallpaper Studio") // 执行语句
                .setContentText("开机自启已开启，点击打开应用") // 执行语句
                .setContentIntent(contentIntent) // 执行语句
                .setAutoCancel(true) // 执行语句
                .setOnlyAlertOnce(true); // 执行语句
        try { // 异常捕获块
            manager.notify(NOTIFICATION_ID, builder.build()); // 执行语句
        } catch (RuntimeException error) { // 捕获并处理异常
            Log.w(TAG, "boot autostart: notification unavailable", error); // 执行语句
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
